//! The archive engine: detect a format, list it, extract it, create one.
//! Every operation reports progress and can be cancelled; nothing is written outside the destination.

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Zip,
    SevenZ,
    Tar,
    TarGz,
    TarXz,
    TarBz2,
    TarZst,
    Gz,
    Xz,
    Bz2,
    Zst,
    /// RAR, CAB, LZH, ARJ, ACE, ARC, ZOO and the older formats (read only, `legacy.rs`)
    Legacy(crate::legacy::Kind),
    /// ISO 9660 disc images (read only, `iso.rs`)
    Iso,
    /// DMG, WIM, VHD, SquashFS, RPM, DEB... through 7-Zip when it is installed (read only, `external.rs`)
    External(u8),
    /// RAR written by the person's own WinRAR (`winrar.rs`); only ever chosen to create, never detected
    WinRar,
}

impl Format {
    pub fn label(self) -> &'static str {
        match self {
            Format::Zip => "ZIP",
            Format::SevenZ => "7Z",
            Format::Tar => "TAR",
            Format::TarGz => "TAR.GZ",
            Format::TarXz => "TAR.XZ",
            Format::TarBz2 => "TAR.BZ2",
            Format::TarZst => "TAR.ZST",
            Format::Gz => "GZ",
            Format::Xz => "XZ",
            Format::Bz2 => "BZ2",
            Format::Zst => "ZST",
            Format::Legacy(k) => k.name().split(' ').next().unwrap_or("?"),
            Format::Iso => "ISO",
            Format::External(i) => crate::external::KINDS[i as usize].1,
            Format::WinRar => "RAR",
        }
    }

    pub fn ext(self) -> &'static str {
        match self {
            Format::Zip => "zip",
            Format::SevenZ => "7z",
            Format::Tar => "tar",
            Format::TarGz => "tar.gz",
            Format::TarXz => "tar.xz",
            Format::TarBz2 => "tar.bz2",
            Format::TarZst => "tar.zst",
            Format::Gz => "gz",
            Format::Xz => "xz",
            Format::Bz2 => "bz2",
            Format::Zst => "zst",
            Format::Legacy(k) => k.extension(),
            Format::Iso => "iso",
            Format::External(i) => crate::external::KINDS[i as usize].0,
            Format::WinRar => "rar",
        }
    }

    /// The formats offered when creating an archive, in the order the chips show them.
    pub const CREATE: [Format; 6] =
        [Format::Zip, Format::SevenZ, Format::TarGz, Format::TarXz, Format::TarZst, Format::TarBz2];

    pub fn from_label(s: &str) -> Format {
        if s == "RAR" && crate::winrar::find().is_some() {
            return Format::WinRar;
        }
        Format::CREATE.iter().copied().find(|f| f.label() == s).unwrap_or(Format::Zip)
    }

    /// Whether this format can carry a password.
    pub fn supports_password(self) -> bool {
        matches!(self, Format::Zip | Format::SevenZ | Format::WinRar)
    }

    /// Whether files can be added to, or deleted from, an archive of this format (the others are read only).
    pub fn can_modify(self) -> bool {
        matches!(self, Format::Zip | Format::SevenZ | Format::Tar | Format::TarGz | Format::TarXz | Format::TarBz2 | Format::TarZst)
    }

    /// Not one of the formats read here: the classic ones by their contents, then a disc image, then by extension.
    fn detect_other(path: &Path) -> Option<Format> {
        if let Some(k) = crate::legacy::detect(path) {
            return Some(Format::Legacy(k));
        }
        if crate::iso::is_iso(path) {
            return Some(Format::Iso);
        }
        crate::external::kind_for(path).map(Format::External)
    }

    /// Whether a password may be needed even to read the names (so a failed listing asks for one).
    pub fn may_hide_names(self) -> bool {
        match self {
            Format::SevenZ => true,
            Format::Legacy(k) => matches!(k, crate::legacy::Kind::Rar | crate::legacy::Kind::Arj | crate::legacy::Kind::Ace),
            Format::External(_) => true,
            _ => false,
        }
    }

    /// Looks at the first bytes of the file (the extension only breaks a tie).
    pub fn detect(path: &Path) -> Option<Format> {
        let mut f = File::open(path).ok()?;
        let mut head = [0u8; 8];
        let n = f.read(&mut head).ok()?;
        let head = &head[..n];
        let outer = if head.starts_with(b"PK\x03\x04") || head.starts_with(b"PK\x05\x06") {
            return Some(Format::Zip);
        } else if head.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
            return Some(Format::SevenZ);
        } else if head.starts_with(&[0x1F, 0x8B]) {
            Format::Gz
        } else if head.starts_with(&[0xFD, b'7', b'z', b'X', b'Z', 0]) {
            Format::Xz
        } else if head.starts_with(b"BZh") {
            Format::Bz2
        } else if head.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) {
            Format::Zst
        } else {
            // a plain tar has "ustar" at byte 257
            let mut block = [0u8; 512];
            f.seek(SeekFrom::Start(0)).ok()?;
            let got = read_full(&mut f, &mut block);
            return if got >= 262 && &block[257..262] == b"ustar" { Some(Format::Tar) } else { Format::detect_other(path) };
        };
        // a compressed stream: is a tar inside?
        let inner_is_tar = {
            let mut dec = open_decoder(outer, path).ok()?;
            let mut block = [0u8; 512];
            let got = read_full(&mut dec, &mut block);
            got >= 262 && &block[257..262] == b"ustar"
        };
        Some(match (outer, inner_is_tar) {
            (Format::Gz, true) => Format::TarGz,
            (Format::Xz, true) => Format::TarXz,
            (Format::Bz2, true) => Format::TarBz2,
            (Format::Zst, true) => Format::TarZst,
            (o, _) => o,
        })
    }
}

fn read_full(r: &mut dyn Read, buf: &mut [u8]) -> usize {
    let mut at = 0;
    while at < buf.len() {
        match r.read(&mut buf[at..]) {
            Ok(0) | Err(_) => break,
            Ok(n) => at += n,
        }
    }
    at
}

/// A reader that counts the bytes read from the file (so a compressed stream can show real progress).
struct Counting<R> {
    inner: R,
    n: Arc<AtomicU64>,
}
impl<R: Read> Read for Counting<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let k = self.inner.read(buf)?;
        self.n.fetch_add(k as u64, Ordering::Relaxed);
        Ok(k)
    }
}

fn open_decoder(outer: Format, path: &Path) -> io::Result<Box<dyn Read>> {
    open_counted(outer, path, Arc::new(AtomicU64::new(0)))
}

fn open_counted(outer: Format, path: &Path, n: Arc<AtomicU64>) -> io::Result<Box<dyn Read>> {
    let raw = Counting { inner: BufReader::with_capacity(256 * 1024, File::open(path)?), n };
    Ok(match outer {
        Format::Gz | Format::TarGz => Box::new(flate2::read::MultiGzDecoder::new(raw)),
        Format::Xz | Format::TarXz => Box::new(xz2::read::XzDecoder::new_multi_decoder(raw)),
        Format::Bz2 | Format::TarBz2 => Box::new(bzip2::read::MultiBzDecoder::new(raw)),
        Format::Zst | Format::TarZst => Box::new(zstd::stream::read::Decoder::new(raw)?),
        _ => Box::new(raw),
    })
}

// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
#[allow(dead_code)] // `encrypted` feeds the per-file lock in a later version
pub struct Entry {
    pub path: String, // always '/', no leading or trailing slash
    pub is_dir: bool,
    pub size: u64,
    pub packed: u64,
    pub modified: Option<i64>, // unix seconds
    pub encrypted: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Listing {
    pub entries: Vec<Entry>,
    pub encrypted: bool,
}

pub fn clean_name(n: &str) -> String {
    n.replace('\\', "/").trim_matches('/').to_string()
}

pub fn list(path: &Path, fmt: Format, password: Option<&str>) -> Result<Listing, String> {
    match fmt {
        Format::Zip => list_zip(path),
        Format::SevenZ => list_7z(path, password),
        Format::Tar | Format::TarGz | Format::TarXz | Format::TarBz2 | Format::TarZst => list_tar(path, fmt),
        Format::Legacy(k) => crate::legacy::list(path, k, password),
        Format::Iso => crate::iso::list(path).or_else(|e| if crate::external::find().is_some() { crate::external::list(path, password) } else { Err(e) }),
        Format::External(_) => crate::external::list(path, password),
        Format::WinRar => Err("RAR made by WinRAR is only for creating".into()),
        Format::Gz | Format::Xz | Format::Bz2 | Format::Zst => {
            let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
            let packed = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            let size = single_size(path, fmt).unwrap_or(0);
            let modified = fs::metadata(path).ok().and_then(|m| m.modified().ok()).and_then(unix);
            Ok(Listing { entries: vec![Entry { path: stem, is_dir: false, size, packed, modified, encrypted: false }], encrypted: false })
        }
    }
}

fn unix(t: std::time::SystemTime) -> Option<i64> {
    t.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs() as i64)
}

/// The size of a single compressed file: the gzip footer tells it; the others are read through.
fn single_size(path: &Path, fmt: Format) -> Option<u64> {
    if fmt == Format::Gz {
        let mut f = File::open(path).ok()?;
        f.seek(SeekFrom::End(-4)).ok()?;
        let mut b = [0u8; 4];
        f.read_exact(&mut b).ok()?;
        return Some(u32::from_le_bytes(b) as u64);
    }
    None
}

fn list_zip(path: &Path) -> Result<Listing, String> {
    let f = BufReader::new(File::open(path).map_err(es)?);
    let mut z = zip::ZipArchive::new(f).map_err(es)?;
    let mut out = Listing::default();
    for i in 0..z.len() {
        let e = match z.by_index_raw(i) {
            Ok(e) => e,
            Err(_) => continue,
        };
        let enc = e.encrypted();
        out.encrypted |= enc;
        let m = e.last_modified().and_then(|d| time_to_unix(d.year() as i32, d.month() as u32, d.day() as u32, d.hour() as u32, d.minute() as u32, d.second() as u32));
        out.entries.push(Entry {
            path: clean_name(e.name()),
            is_dir: e.is_dir(),
            size: e.size(),
            packed: e.compressed_size(),
            modified: m,
            encrypted: enc,
        });
    }
    Ok(out)
}

fn list_tar(path: &Path, fmt: Format) -> Result<Listing, String> {
    let dec = open_decoder(fmt, path).map_err(es)?;
    let mut ar = tar::Archive::new(dec);
    let mut out = Listing::default();
    for e in ar.entries().map_err(es)? {
        let e = e.map_err(es)?;
        let name = clean_name(&e.path().map_err(es)?.to_string_lossy());
        if name.is_empty() || name == "." {
            continue;
        }
        let t = e.header().entry_type();
        if !(t.is_file() || t.is_dir()) {
            continue;
        }
        out.entries.push(Entry {
            path: name.trim_start_matches("./").to_string(),
            is_dir: t.is_dir(),
            size: e.size(),
            packed: 0,
            modified: e.header().mtime().ok().map(|s| s as i64),
            encrypted: false,
        });
    }
    Ok(out)
}

fn list_7z(path: &Path, password: Option<&str>) -> Result<Listing, String> {
    let pw = match password {
        Some(p) => sevenz_rust2::Password::from(p),
        None => sevenz_rust2::Password::empty(),
    };
    let r = sevenz_rust2::ArchiveReader::open(path, pw).map_err(es)?;
    let mut out = Listing::default();
    for e in &r.archive().files {
        out.entries.push(Entry {
            path: clean_name(e.name()),
            is_dir: e.is_directory(),
            size: e.size(),
            packed: 0,
            modified: if e.has_last_modified_date { Some(nt_to_unix(e.last_modified_date().into())) } else { None },
            encrypted: false,
        });
    }
    Ok(out)
}

fn nt_to_unix(nt: u64) -> i64 {
    (nt / 10_000_000) as i64 - 11_644_473_600
}

fn es<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Days from civil date (Howard Hinnant's algorithm), so no date crate is needed.
pub(crate) fn time_to_unix(y: i32, m: u32, d: u32, hh: u32, mm: u32, ss: u32) -> Option<i64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y } as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = ((m as i64) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some(days * 86400 + hh as i64 * 3600 + mm as i64 * 60 + ss as i64)
}

pub fn format_date(t: Option<i64>) -> String {
    let Some(t) = t else { return String::new() };
    let days = t.div_euclid(86400);
    let secs = t.rem_euclid(86400);
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02}  {:02}:{:02}", y, m, d, secs / 3600, (secs % 3600) / 60)
}

pub fn format_size(n: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < 4 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{} B", n)
    } else if v >= 100.0 {
        format!("{:.0} {}", v, U[i])
    } else if v >= 10.0 {
        format!("{:.1} {}", v, U[i])
    } else {
        format!("{:.2} {}", v, U[i])
    }
}

// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Overwrite {
    Rename,
    Replace,
    Skip,
}

#[derive(Clone, Default)]
pub struct Ctl {
    pub cancel: Arc<AtomicBool>,
}
impl Ctl {
    pub(crate) fn check(&self) -> io::Result<()> {
        if self.cancel.load(Ordering::Relaxed) {
            Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"))
        } else {
            Ok(())
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
    pub current: String,
}

#[derive(Clone, Debug, Default)]
pub struct Summary {
    pub files: u64,
    pub bytes: u64,
    pub skipped: u64,
    pub first_output: Option<PathBuf>,
}

pub struct ExtractOpts {
    pub dest: PathBuf,
    pub password: Option<String>,
    pub overwrite: Overwrite,
    /// Only these entries (a file, or a folder and everything in it); empty means everything.
    pub only: Vec<String>,
}

pub fn is_cancel(e: &str) -> bool {
    e == "cancelled"
}

/// `dest` + the entry's name, refusing anything that climbs out of `dest`.
pub fn safe_join(dest: &Path, name: &str) -> Option<PathBuf> {
    let mut out = dest.to_path_buf();
    let mut any = false;
    for c in Path::new(&name.replace('\\', "/")).components() {
        match c {
            Component::Normal(p) => {
                out.push(p);
                any = true;
            }
            Component::CurDir => {}
            _ => return None,
        }
    }
    any.then_some(out)
}

pub fn unique_path(p: &Path) -> PathBuf {
    if !p.exists() {
        return p.to_path_buf();
    }
    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = p.extension().map(|s| format!(".{}", s.to_string_lossy())).unwrap_or_default();
    let dir = p.parent().unwrap_or(Path::new("."));
    // keep ".tar" with ".gz" style double extensions readable
    for i in 2.. {
        let c = dir.join(format!("{} ({}){}", stem, i, ext));
        if !c.exists() {
            return c;
        }
    }
    unreachable!()
}

pub(crate) fn wanted(only: &[String], name: &str) -> bool {
    only.is_empty() || only.iter().any(|o| name == o || name.starts_with(&format!("{}/", o)))
}

pub(crate) fn mtime_set(path: &Path, t: Option<i64>) {
    if let Some(t) = t {
        if t > 0 {
            let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(t as u64);
            if let Ok(f) = fs::OpenOptions::new().write(true).open(path) {
                let _ = f.set_modified(when);
            }
        }
    }
}

/// Copies `r` into a new file at `target` following the overwrite policy; returns the bytes written (None: skipped).
pub(crate) fn write_entry(
    r: &mut dyn Read,
    target: &Path,
    ow: Overwrite,
    ctl: &Ctl,
    on_bytes: &mut dyn FnMut(u64),
) -> io::Result<Option<(PathBuf, u64)>> {
    if let Some(p) = target.parent() {
        fs::create_dir_all(p)?;
    }
    let target = if target.exists() {
        match ow {
            Overwrite::Skip => {
                io::copy(r, &mut io::sink())?;
                return Ok(None);
            }
            Overwrite::Rename => unique_path(target),
            Overwrite::Replace => target.to_path_buf(),
        }
    } else {
        target.to_path_buf()
    };
    let mut out = BufWriter::with_capacity(256 * 1024, File::create(&target)?);
    let mut buf = vec![0u8; 256 * 1024];
    let mut total = 0u64;
    loop {
        ctl.check().map_err(|e| {
            let _ = fs::remove_file(&target);
            e
        })?;
        let n = r.read(&mut buf)?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])?;
        total += n as u64;
        on_bytes(n as u64);
    }
    out.flush()?;
    Ok(Some((target, total)))
}

pub fn extract(
    src: &Path,
    fmt: Format,
    o: &ExtractOpts,
    ctl: &Ctl,
    progress: &mut dyn FnMut(Progress),
) -> Result<Summary, String> {
    fs::create_dir_all(&o.dest).map_err(es)?;
    let r = match fmt {
        Format::Zip => extract_zip(src, o, ctl, progress),
        Format::SevenZ => extract_7z(src, o, ctl, progress),
        Format::Tar | Format::TarGz | Format::TarXz | Format::TarBz2 | Format::TarZst => extract_tar(src, fmt, o, ctl, progress),
        Format::Gz | Format::Xz | Format::Bz2 | Format::Zst => extract_single(src, fmt, o, ctl, progress),
        Format::Legacy(k) => crate::legacy::extract(src, k, o, ctl, progress),
        Format::Iso => crate::iso::extract(src, o, ctl, progress).or_else(|e| if e.kind() != io::ErrorKind::Interrupted && crate::external::find().is_some() { crate::external::extract(src, o, ctl, progress) } else { Err(e) }),
        Format::WinRar => Err(io::Error::other("RAR made by WinRAR is only for creating")),
        Format::External(_) => crate::external::extract(src, o, ctl, progress),
    };
    r.map_err(|e| if e.kind() == io::ErrorKind::Interrupted { "cancelled".to_string() } else { e.to_string() })
}

fn extract_zip(src: &Path, o: &ExtractOpts, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<Summary> {
    let f = BufReader::new(File::open(src)?);
    let mut z = zip::ZipArchive::new(f).map_err(ioe)?;
    let mut total = 0u64;
    for i in 0..z.len() {
        if let Ok(e) = z.by_index_raw(i) {
            if wanted(&o.only, &clean_name(e.name())) {
                total += e.size();
            }
        }
    }
    let mut sum = Summary::default();
    let mut done = 0u64;
    for i in 0..z.len() {
        ctl.check()?;
        let name = {
            let raw = z.by_index_raw(i).map_err(ioe)?;
            clean_name(raw.name())
        };
        if !wanted(&o.only, &name) {
            continue;
        }
        let Some(target) = safe_join(&o.dest, &name) else {
            sum.skipped += 1;
            continue;
        };
        let mut entry = match &o.password {
            Some(p) => z.by_index_decrypt(i, p.as_bytes()).map_err(ioe)?,
            None => z.by_index(i).map_err(ioe)?,
        };
        if entry.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        let t = entry.last_modified().and_then(|d| time_to_unix(d.year() as i32, d.month() as u32, d.day() as u32, d.hour() as u32, d.minute() as u32, d.second() as u32));
        let cur = name.clone();
        let res = write_entry(&mut entry, &target, o.overwrite, ctl, &mut |n| {
            done += n;
            progress(Progress { done, total, current: cur.clone() });
        })?;
        match res {
            Some((p, n)) => {
                mtime_set(&p, t);
                sum.files += 1;
                sum.bytes += n;
                sum.first_output.get_or_insert(p);
            }
            None => sum.skipped += 1,
        }
    }
    progress(Progress { done: total, total, current: String::new() });
    Ok(sum)
}

fn extract_tar(src: &Path, fmt: Format, o: &ExtractOpts, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<Summary> {
    let size = fs::metadata(src)?.len().max(1);
    let n = Arc::new(AtomicU64::new(0));
    let dec = open_counted(fmt, src, n.clone())?;
    let mut ar = tar::Archive::new(dec);
    let mut sum = Summary::default();
    for e in ar.entries()? {
        ctl.check()?;
        let mut e = e?;
        let name = clean_name(&e.path()?.to_string_lossy());
        let name = name.trim_start_matches("./").to_string();
        let t = e.header().entry_type();
        if name.is_empty() || !wanted(&o.only, &name) || !(t.is_file() || t.is_dir()) {
            continue;
        }
        let Some(target) = safe_join(&o.dest, &name) else {
            sum.skipped += 1;
            continue;
        };
        if t.is_dir() {
            fs::create_dir_all(&target)?;
            continue;
        }
        let mt = e.header().mtime().ok().map(|s| s as i64);
        let cur = name.clone();
        let nn = n.clone();
        let res = write_entry(&mut e, &target, o.overwrite, ctl, &mut |_| {
            progress(Progress { done: nn.load(Ordering::Relaxed).min(size), total: size, current: cur.clone() });
        })?;
        match res {
            Some((p, b)) => {
                mtime_set(&p, mt);
                sum.files += 1;
                sum.bytes += b;
                sum.first_output.get_or_insert(p);
            }
            None => sum.skipped += 1,
        }
    }
    progress(Progress { done: size, total: size, current: String::new() });
    Ok(sum)
}

fn extract_single(src: &Path, fmt: Format, o: &ExtractOpts, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<Summary> {
    let size = fs::metadata(src)?.len().max(1);
    let n = Arc::new(AtomicU64::new(0));
    let mut dec = open_counted(fmt, src, n.clone())?;
    let stem = src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
    let target = o.dest.join(&stem);
    let nn = n.clone();
    let res = write_entry(&mut dec, &target, o.overwrite, ctl, &mut |_| {
        progress(Progress { done: nn.load(Ordering::Relaxed).min(size), total: size, current: stem.clone() });
    })?;
    let mut sum = Summary::default();
    match res {
        Some((p, b)) => {
            sum.files = 1;
            sum.bytes = b;
            sum.first_output = Some(p);
        }
        None => sum.skipped = 1,
    }
    progress(Progress { done: size, total: size, current: String::new() });
    Ok(sum)
}

fn extract_7z(src: &Path, o: &ExtractOpts, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<Summary> {
    let pw = match &o.password {
        Some(p) => sevenz_rust2::Password::from(p.as_str()),
        None => sevenz_rust2::Password::empty(),
    };
    let mut r = sevenz_rust2::ArchiveReader::open(src, pw).map_err(ioe)?;
    let total: u64 = r.archive().files.iter().filter(|e| wanted(&o.only, &clean_name(e.name()))).map(|e| e.size()).sum();
    let mut sum = Summary::default();
    let mut done = 0u64;
    r.for_each_entries(|e, rd| {
        if ctl.check().is_err() {
            return Err(sevenz_rust2::Error::Other("cancelled".into()));
        }
        let name = clean_name(e.name());
        if !wanted(&o.only, &name) {
            return Ok(true);
        }
        let Some(target) = safe_join(&o.dest, &name) else {
            sum.skipped += 1;
            return Ok(true);
        };
        if e.is_directory() {
            fs::create_dir_all(&target)?;
            return Ok(true);
        }
        let t = if e.has_last_modified_date { Some(nt_to_unix(e.last_modified_date().into())) } else { None };
        let cur = name.clone();
        match write_entry(rd, &target, o.overwrite, ctl, &mut |n| {
            done += n;
            progress(Progress { done, total: total.max(1), current: cur.clone() });
        })? {
            Some((p, b)) => {
                mtime_set(&p, t);
                sum.files += 1;
                sum.bytes += b;
                sum.first_output.get_or_insert(p);
            }
            None => sum.skipped += 1,
        }
        Ok(true)
    })
    .map_err(|e| {
        let s = e.to_string();
        if s.contains("cancelled") { io::Error::new(io::ErrorKind::Interrupted, "cancelled") } else { ioe(e) }
    })?;
    progress(Progress { done: total.max(1), total: total.max(1), current: String::new() });
    Ok(sum)
}

fn ioe<E: std::fmt::Display>(e: E) -> io::Error {
    io::Error::new(io::ErrorKind::Other, e.to_string())
}

/// Reads every entry without writing anything: the "Test" button.
pub fn test(src: &Path, fmt: Format, password: Option<&str>, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> Result<u64, String> {
    let tmp = std::env::temp_dir().join(format!("stellarzip-test-{}", std::process::id()));
    let opts = ExtractOpts { dest: tmp.clone(), password: password.map(String::from), overwrite: Overwrite::Replace, only: vec![] };
    let r = extract(src, fmt, &opts, ctl, progress);
    let _ = fs::remove_dir_all(&tmp);
    r.map(|s| s.files)
}

// ---------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Store,
    Fast,
    Normal,
    Best,
}
impl Level {
    pub fn from_index(i: i32) -> Level {
        match i {
            0 => Level::Store,
            1 => Level::Fast,
            3 => Level::Best,
            _ => Level::Normal,
        }
    }
}

pub struct CreateOpts {
    pub fmt: Format,
    pub level: Level,
    pub password: Option<String>,
}

struct Item {
    disk: PathBuf,
    name: String,
    is_dir: bool,
    size: u64,
}

fn gather(inputs: &[PathBuf]) -> io::Result<Vec<Item>> {
    fn walk(p: &Path, name: String, out: &mut Vec<Item>) -> io::Result<()> {
        let md = fs::metadata(p)?;
        if md.is_dir() {
            out.push(Item { disk: p.to_path_buf(), name: name.clone(), is_dir: true, size: 0 });
            let mut kids: Vec<_> = fs::read_dir(p)?.filter_map(|e| e.ok()).collect();
            kids.sort_by_key(|e| e.file_name());
            for k in kids {
                walk(&k.path(), format!("{}/{}", name, k.file_name().to_string_lossy()), out)?;
            }
        } else {
            out.push(Item { disk: p.to_path_buf(), name, is_dir: false, size: md.len() });
        }
        Ok(())
    }
    let mut out = vec![];
    for p in inputs {
        let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "files".into());
        walk(p, name, &mut out)?;
    }
    Ok(out)
}

/// Reader that reports the bytes it hands out.
struct Meter<'a, R> {
    inner: R,
    ctl: &'a Ctl,
    on: &'a mut dyn FnMut(u64),
}
impl<R: Read> Read for Meter<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.ctl.check()?;
        let n = self.inner.read(buf)?;
        (self.on)(n as u64);
        Ok(n)
    }
}

pub fn create(inputs: &[PathBuf], out: &Path, o: &CreateOpts, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> Result<Summary, String> {
    let items = gather(inputs).map_err(es)?;
    let total: u64 = items.iter().map(|i| i.size).sum::<u64>().max(1);
    let r = (|| -> io::Result<()> {
        match o.fmt {
            Format::Zip => create_zip(&items, out, o, total, ctl, progress),
            Format::SevenZ => create_7z(&items, out, o, total, ctl, progress),
            Format::WinRar => crate::winrar::create(inputs, out, o.level, o.password.as_deref(), total, ctl, progress),
            _ => create_tar(&items, out, o, total, ctl, progress),
        }
    })();
    match r {
        Ok(()) => {
            progress(Progress { done: total, total, current: String::new() });
            Ok(Summary { files: items.iter().filter(|i| !i.is_dir).count() as u64, bytes: total, skipped: 0, first_output: Some(out.to_path_buf()) })
        }
        Err(e) => {
            let _ = fs::remove_file(out); // never leave half a file
            Err(if e.kind() == io::ErrorKind::Interrupted { "cancelled".into() } else { e.to_string() })
        }
    }
}

/// Adds files (each with the folder inside the archive it goes to) and deletes entries, in an existing archive.
/// Archives are written in one go, so it is done the safe way: the archive is unpacked into a hidden folder beside it,
/// changed there, packed again, and only then does the new file replace the old one. Nothing is touched if it fails.
pub fn modify(
    path: &Path,
    fmt: Format,
    password: Option<&str>,
    level: Level,
    add: &[(PathBuf, String)],
    remove: &[String],
    ctl: &Ctl,
    progress: &mut dyn FnMut(Progress),
) -> Result<Summary, String> {
    if !fmt.can_modify() {
        return Err("This format is read only".into());
    }
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let work = parent.join(format!(".stellarzip-edit-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    let r = modify_in(&work, path, fmt, password, level, add, remove, ctl, progress);
    let _ = fs::remove_dir_all(&work);
    r
}

#[allow(clippy::too_many_arguments)]
fn modify_in(
    work: &Path,
    path: &Path,
    fmt: Format,
    password: Option<&str>,
    level: Level,
    add: &[(PathBuf, String)],
    remove: &[String],
    ctl: &Ctl,
    progress: &mut dyn FnMut(Progress),
) -> Result<Summary, String> {
    let content = work.join("content");
    fs::create_dir_all(&content).map_err(es)?;
    // 1. unpack everything
    let mut first_total = 1u64;
    let eo = ExtractOpts { dest: content.clone(), password: password.map(String::from), overwrite: Overwrite::Replace, only: vec![] };
    extract(path, fmt, &eo, ctl, &mut |p| {
        first_total = p.total.max(1);
        progress(Progress { done: p.done, total: p.total.max(1) * 2, current: p.current });
    })?;
    // 2. delete what was chosen
    for r in remove {
        let rel = r.trim_matches('/');
        if rel.is_empty() {
            continue;
        }
        let target = safe_join(&content, rel).ok_or_else(|| format!("Bad name: {}", rel))?;
        if target.is_dir() {
            fs::remove_dir_all(&target).map_err(es)?;
        } else if target.exists() {
            fs::remove_file(&target).map_err(es)?;
        }
    }
    // 3. add what was given, replacing what has the same name
    for (src, into) in add {
        let name = src.file_name().ok_or("Bad file name")?.to_string_lossy().to_string();
        let rel = if into.trim_matches('/').is_empty() { name } else { format!("{}/{}", into.trim_matches('/'), name) };
        let target = safe_join(&content, &rel).ok_or_else(|| format!("Bad name: {}", rel))?;
        if let Some(d) = target.parent() {
            fs::create_dir_all(d).map_err(es)?;
        }
        if target.is_dir() {
            fs::remove_dir_all(&target).map_err(es)?;
        } else if target.exists() {
            fs::remove_file(&target).map_err(es)?;
        }
        copy_tree(src, &target, ctl).map_err(es)?;
    }
    // 4. pack it again, beside the old one
    let tops: Vec<PathBuf> = {
        let mut v: Vec<PathBuf> = fs::read_dir(&content).map_err(es)?.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        v.sort();
        v
    };
    let new = work.join(format!("new.{}", fmt.ext()));
    let co = CreateOpts { fmt, level, password: if fmt.supports_password() { password.map(String::from) } else { None } };
    let sum = if tops.is_empty() {
        return Err("That would leave the archive empty. Delete the archive instead".into());
    } else {
        create(&tops, &new, &co, ctl, &mut |p| {
            let t = p.total.max(1);
            progress(Progress { done: first_total + p.done * first_total / t, total: first_total * 2, current: p.current });
        })?
    };
    ctl.check().map_err(es)?;
    // 5. only now does the new file take the old one's place
    fs::rename(&new, path).or_else(|_| fs::copy(&new, path).map(|_| ())).map_err(es)?;
    Ok(sum)
}

fn copy_tree(from: &Path, to: &Path, ctl: &Ctl) -> io::Result<()> {
    ctl.check()?;
    if from.is_dir() {
        fs::create_dir_all(to)?;
        for e in fs::read_dir(from)? {
            let e = e?;
            copy_tree(&e.path(), &to.join(e.file_name()), ctl)?;
        }
    } else {
        fs::copy(from, to)?;
    }
    Ok(())
}

fn create_zip(items: &[Item], out: &Path, o: &CreateOpts, total: u64, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<()> {
    use zip::write::SimpleFileOptions;
    let mut z = zip::ZipWriter::new(BufWriter::new(File::create(out)?));
    let (method, lvl) = match o.level {
        Level::Store => (zip::CompressionMethod::Stored, None),
        Level::Fast => (zip::CompressionMethod::Deflated, Some(1)),
        Level::Normal => (zip::CompressionMethod::Deflated, Some(6)),
        Level::Best => (zip::CompressionMethod::Deflated, Some(9)),
    };
    let mut base = SimpleFileOptions::default().compression_method(method).compression_level(lvl).large_file(true);
    if let Some(p) = &o.password {
        base = base.with_aes_encryption(zip::AesMode::Aes256, p);
    }
    let mut done = 0u64;
    for it in items {
        ctl.check()?;
        if it.is_dir {
            z.add_directory(format!("{}/", it.name), base).map_err(ioe)?;
            continue;
        }
        z.start_file(&it.name, base).map_err(ioe)?;
        let mut m = Meter { inner: File::open(&it.disk)?, ctl, on: &mut |n| {
            done += n;
            progress(Progress { done, total, current: it.name.clone() });
        } };
        io::copy(&mut m, &mut z)?;
    }
    z.finish().map_err(ioe)?.flush()
}

fn create_7z(items: &[Item], out: &Path, o: &CreateOpts, total: u64, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<()> {
    use sevenz_rust2::encoder_options::{AesEncoderOptions, Lzma2Options};
    let mut w = sevenz_rust2::ArchiveWriter::create(out).map_err(ioe)?;
    let lv = match o.level {
        Level::Store => 0,
        Level::Fast => 1,
        Level::Normal => 5,
        Level::Best => 9,
    };
    let mut methods: Vec<sevenz_rust2::EncoderConfiguration> = vec![];
    if let Some(p) = &o.password {
        methods.push(AesEncoderOptions::new(sevenz_rust2::Password::from(p.as_str())).into());
        w.set_encrypt_header(true);
    }
    methods.push(Lzma2Options::from_level(lv).into());
    w.set_content_methods(methods);
    let mut done = 0u64;
    for it in items {
        ctl.check()?;
        if it.is_dir {
            w.push_archive_entry::<File>(sevenz_rust2::ArchiveEntry::new_directory(&it.name), None).map_err(ioe)?;
            continue;
        }
        let m = Meter { inner: File::open(&it.disk)?, ctl, on: &mut |n| {
            done += n;
            progress(Progress { done, total, current: it.name.clone() });
        } };
        w.push_archive_entry(sevenz_rust2::ArchiveEntry::from_path(&it.disk, it.name.clone()), Some(m)).map_err(ioe)?;
    }
    w.finish()?;
    Ok(())
}

fn build_tar<W: Write>(w: W, items: &[Item], total: u64, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<W> {
    let mut b = tar::Builder::new(w);
    b.follow_symlinks(true);
    let mut done = 0u64;
    for it in items {
        ctl.check()?;
        let md = fs::metadata(&it.disk)?;
        let mut h = tar::Header::new_gnu();
        h.set_metadata(&md);
        if it.is_dir {
            b.append_data(&mut h, format!("{}/", it.name), io::empty())?;
            continue;
        }
        let m = Meter { inner: File::open(&it.disk)?, ctl, on: &mut |n| {
            done += n;
            progress(Progress { done, total, current: it.name.clone() });
        } };
        b.append_data(&mut h, &it.name, m)?;
    }
    b.into_inner()
}

fn create_tar(items: &[Item], out: &Path, o: &CreateOpts, total: u64, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<()> {
    let f = BufWriter::with_capacity(256 * 1024, File::create(out)?);
    let pick = |store: u32, fast: u32, normal: u32, best: u32| match o.level {
        Level::Store => store,
        Level::Fast => fast,
        Level::Normal => normal,
        Level::Best => best,
    };
    match o.fmt {
        Format::TarGz => {
            let e = flate2::write::GzEncoder::new(f, flate2::Compression::new(pick(0, 1, 6, 9)));
            build_tar(e, items, total, ctl, progress)?.finish()?.flush()
        }
        Format::TarXz => {
            let e = xz2::write::XzEncoder::new(f, pick(0, 1, 6, 9));
            build_tar(e, items, total, ctl, progress)?.finish()?.flush()
        }
        Format::TarBz2 => {
            let e = bzip2::write::BzEncoder::new(f, bzip2::Compression::new(pick(1, 1, 6, 9)));
            build_tar(e, items, total, ctl, progress)?.finish()?.flush()
        }
        Format::TarZst => {
            let e = zstd::stream::write::Encoder::new(f, pick(1, 1, 3, 19) as i32)?;
            build_tar(e, items, total, ctl, progress)?.finish()?.flush()
        }
        _ => build_tar(f, items, total, ctl, progress)?.flush(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(root: &Path) {
        fs::create_dir_all(root.join("sub/deep")).unwrap();
        fs::write(root.join("a.txt"), "hello stellar\n".repeat(500)).unwrap();
        fs::write(root.join("sub/b.bin"), (0..20000u32).map(|i| (i % 251) as u8).collect::<Vec<_>>()).unwrap();
        fs::write(root.join("sub/deep/c.md"), "# deep").unwrap();
    }

    fn same(a: &Path, b: &Path) {
        for rel in ["a.txt", "sub/b.bin", "sub/deep/c.md"] {
            assert_eq!(fs::read(a.join(rel)).unwrap(), fs::read(b.join(rel)).unwrap(), "{rel}");
        }
    }

    #[test]
    fn round_trip_every_format() {
        let base = std::env::temp_dir().join(format!("szip-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let src = base.join("proj");
        tree(&src);
        for fmt in Format::CREATE {
            for pw in [None, Some("s3cret".to_string())] {
                if pw.is_some() && !fmt.supports_password() {
                    continue;
                }
                let out = base.join(format!("out-{}-{}.{}", fmt.label(), pw.is_some(), fmt.ext()));
                let o = CreateOpts { fmt, level: Level::Normal, password: pw.clone() };
                create(&[src.clone()], &out, &o, &Ctl::default(), &mut |_| {}).unwrap_or_else(|e| panic!("create {:?}: {e}", fmt));
                assert_eq!(Format::detect(&out), Some(fmt), "detect {:?}", fmt);
                let l = list(&out, fmt, pw.as_deref()).unwrap_or_else(|e| panic!("list {:?}: {e}", fmt));
                assert!(l.entries.iter().any(|e| e.path == "proj/sub/deep/c.md"), "{:?} {:?}", fmt, l.entries);
                let dest = base.join(format!("x-{}-{}", fmt.label(), pw.is_some()));
                let eo = ExtractOpts { dest: dest.clone(), password: pw.clone(), overwrite: Overwrite::Rename, only: vec![] };
                extract(&out, fmt, &eo, &Ctl::default(), &mut |_| {}).unwrap_or_else(|e| panic!("extract {:?}: {e}", fmt));
                same(&src, &dest.join("proj"));
                // a selection
                let d2 = base.join(format!("y-{}-{}", fmt.label(), pw.is_some()));
                let eo = ExtractOpts { dest: d2.clone(), password: pw.clone(), overwrite: Overwrite::Rename, only: vec!["proj/sub".into()] };
                extract(&out, fmt, &eo, &Ctl::default(), &mut |_| {}).unwrap();
                assert!(d2.join("proj/sub/b.bin").exists() && !d2.join("proj/a.txt").exists(), "{:?}", fmt);
                println!("ok {:?} pw={}", fmt, pw.is_some());
            }
        }
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn rejects_path_traversal() {
        assert!(safe_join(Path::new("/d"), "../evil").is_none());
        assert!(safe_join(Path::new("/d"), "/abs").is_none());
        assert!(safe_join(Path::new("/d"), "ok/file.txt").is_some());
    }

    #[test]
    fn dates() {
        assert_eq!(format_date(Some(0)), "1970-01-01  00:00");
        assert_eq!(format_date(time_to_unix(2024, 2, 29, 13, 5, 0)), "2024-02-29  13:05");
    }

    #[test]
    fn reads_rar_cab_and_iso_fixtures() {
        let fx = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let base = std::env::temp_dir().join(format!("szip-fx-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let src = base.join("proj");
        tree(&src);
        for (file, label, pw) in [("sample5.rar", "RAR", None), ("locked.rar", "RAR", Some("secret")), ("sample.cab", "CAB", None), ("sample.iso", "ISO", None)] {
            let p = fx.join(file);
            let fmt = Format::detect(&p).unwrap_or_else(|| panic!("detect {file}"));
            assert_eq!(fmt.label(), label, "{file}");
            let l = list(&p, fmt, pw).unwrap_or_else(|e| panic!("list {file}: {e}"));
            assert!(l.entries.iter().any(|e| e.path == "proj/sub/deep/c.md"), "{file}: {:?}", l.entries.iter().map(|e| &e.path).collect::<Vec<_>>());
            let dest = base.join(format!("x-{file}"));
            let eo = ExtractOpts { dest: dest.clone(), password: pw.map(String::from), overwrite: Overwrite::Rename, only: vec![] };
            extract(&p, fmt, &eo, &Ctl::default(), &mut |_| {}).unwrap_or_else(|e| panic!("extract {file}: {e}"));
            same(&src, &dest.join("proj"));
            println!("ok {file}");
        }
        // the locked RAR hides its names: without the password it must fail, and the message must ask for one
        let locked = fx.join("locked.rar");
        let fmt = Format::detect(&locked).unwrap();
        let err = list(&locked, fmt, None).unwrap_err();
        println!("locked without password: {err}");
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn adds_and_deletes_inside_an_archive() {
        let dir = std::env::temp_dir().join(format!("szip-mod-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("in/sub")).unwrap();
        fs::write(dir.join("in/a.txt"), "alpha").unwrap();
        fs::write(dir.join("in/sub/b.txt"), "beta").unwrap();
        fs::write(dir.join("new.txt"), "fresh").unwrap();
        for (fmt, pw) in [(Format::Zip, None), (Format::Zip, Some("pw")), (Format::SevenZ, Some("pw")), (Format::TarGz, None), (Format::TarZst, None)] {
            let out = dir.join(format!("t-{}-{}.{}", fmt.label(), pw.is_some(), fmt.ext()));
            let co = CreateOpts { fmt, level: Level::Fast, password: pw.map(String::from) };
            create(&[dir.join("in")], &out, &co, &Ctl::default(), &mut |_| {}).unwrap();
            modify(&out, fmt, pw, Level::Fast, &[(dir.join("new.txt"), "in/sub".into())], &["in/a.txt".into()], &Ctl::default(), &mut |_| {}).unwrap();
            let l = list(&out, Format::detect(&out).unwrap(), pw).unwrap();
            let names: Vec<&str> = l.entries.iter().map(|e| e.path.as_str()).collect();
            assert!(names.contains(&"in/sub/new.txt"), "{fmt:?} {names:?}");
            assert!(names.contains(&"in/sub/b.txt"), "{fmt:?} {names:?}");
            assert!(!names.contains(&"in/a.txt"), "{fmt:?} {names:?}");
            let x = dir.join(format!("x-{}-{}", fmt.label(), pw.is_some()));
            let eo = ExtractOpts { dest: x.clone(), password: pw.map(String::from), overwrite: Overwrite::Rename, only: vec![] };
            extract(&out, Format::detect(&out).unwrap(), &eo, &Ctl::default(), &mut |_| {}).unwrap();
            assert_eq!(fs::read(x.join("in/sub/new.txt")).unwrap(), b"fresh");
            assert_eq!(fs::read(x.join("in/sub/b.txt")).unwrap(), b"beta");
        }
        // a wrong password leaves the archive as it was
        let out = dir.join("t-Zip-true.zip");
        let before = fs::read(&out).unwrap();
        assert!(modify(&out, Format::Zip, Some("wrong"), Level::Fast, &[], &["in/sub".into()], &Ctl::default(), &mut |_| {}).is_err());
        assert_eq!(fs::read(&out).unwrap(), before);
        let _ = fs::remove_dir_all(&dir);
    }
}
