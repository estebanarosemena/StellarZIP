//! The read-only formats: RAR (1.3 to 7), CAB, LZH/LHA, ARJ, ACE, ARC, ZOO and the older ones, through `unarc-rs`
//! (pure Rust, no other program needed). ZIP, 7Z and TAR have their own code in `archive.rs`.

use crate::archive::{clean_name, safe_join, wanted, write_entry, Ctl, Entry, ExtractOpts, Listing, Progress, Summary};
use std::fs::{self, File};
use std::io::{self, BufReader, Write};
use std::path::Path;
use unarc_rs::unified::{ArchiveEntry, ArchiveEntryKind, ArchiveFormat as Uf, ArchiveOptions};

pub type Kind = Uf;

/// The formats `archive.rs` already reads itself.
fn native(f: Uf) -> bool {
    matches!(
        f,
        Uf::Zip | Uf::SevenZ | Uf::Tar | Uf::Tgz | Uf::Tbz | Uf::Txz | Uf::Tzst | Uf::Gz | Uf::Bz2 | Uf::Xz | Uf::Zst
    )
}

/// What the file is, by its contents first and its extension second; None when it is not one of these.
pub fn detect(path: &Path) -> Option<Kind> {
    let mut f = File::open(path).ok()?;
    let k = Uf::detect(&mut f, Some(path)).ok()??;
    if native(k) {
        None
    } else {
        Some(k)
    }
}

fn options(password: Option<&str>) -> ArchiveOptions {
    // A person extracting their own archive may have entries over 1 GiB: no size limit (the disk is the limit)
    let mut o = ArchiveOptions::new().with_max_entry_size(None).with_max_total_size(None);
    if let Some(p) = password {
        o = o.with_password(p);
    }
    o
}

fn ioe<E: std::fmt::Display>(e: E) -> io::Error {
    io::Error::other(e.to_string())
}

fn when(e: &ArchiveEntry) -> Option<i64> {
    e.modified_time().and_then(|d| crate::archive::time_to_unix(d.year() as i32, d.month() as u32, d.day() as u32, d.hour() as u32, d.minute() as u32, d.second() as u32))
}

fn is_dir(e: &ArchiveEntry) -> bool {
    e.is_directory() || e.kind() == ArchiveEntryKind::Directory
}

fn open(path: &Path, k: Kind, password: Option<&str>) -> Result<unarc_rs::unified::UnifiedArchive<BufReader<File>>, String> {
    let f = File::open(path).map_err(|e| e.to_string())?;
    k.open_with_options(BufReader::with_capacity(256 * 1024, f), options(password)).map_err(|e| e.to_string())
}

pub fn list(path: &Path, k: Kind, password: Option<&str>) -> Result<Listing, String> {
    let mut a = open(path, k, password)?;
    let mut out = Listing::default();
    while let Some(e) = a.next_entry().map_err(|e| e.to_string())? {
        let name = clean_name(e.name());
        if name.is_empty() {
            continue;
        }
        let enc = e.is_encrypted();
        out.encrypted |= enc;
        out.entries.push(Entry {
            path: name,
            is_dir: is_dir(&e),
            size: e.original_size(),
            packed: e.compressed_size(),
            modified: when(&e),
            encrypted: enc,
        });
        // some formats need the entry to be skipped before the next one is read
        a.skip(&e).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// A writer that counts, reports and honours the stop button.
struct Sink<'a, W: Write> {
    inner: W,
    ctl: &'a Ctl,
    on: &'a mut dyn FnMut(u64),
}
impl<W: Write> Write for Sink<'_, W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.ctl.check()?;
        let n = self.inner.write(buf)?;
        (self.on)(n as u64);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

pub fn extract(path: &Path, k: Kind, o: &ExtractOpts, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<Summary> {
    // the total comes from a first pass over the headers
    let total: u64 = list(path, k, o.password.as_deref()).map_err(ioe)?.entries.iter().filter(|e| wanted(&o.only, &e.path)).map(|e| e.size).sum::<u64>().max(1);
    let opts = options(o.password.as_deref());
    let mut a = open(path, k, o.password.as_deref()).map_err(ioe)?;
    let mut sum = Summary::default();
    let mut done = 0u64;
    while let Some(e) = a.next_entry().map_err(ioe)? {
        ctl.check()?;
        let name = clean_name(e.name());
        if name.is_empty() || !wanted(&o.only, &name) {
            a.skip_with_options(&e, &opts).map_err(ioe)?;
            continue;
        }
        let Some(target) = safe_join(&o.dest, &name) else {
            sum.skipped += 1;
            a.skip_with_options(&e, &opts).map_err(ioe)?;
            continue;
        };
        if is_dir(&e) {
            fs::create_dir_all(&target)?;
            continue;
        }
        if matches!(e.kind(), ArchiveEntryKind::SymbolicLink | ArchiveEntryKind::HardLink | ArchiveEntryKind::Special) {
            sum.skipped += 1; // links and devices are not recreated: they could point out of the destination
            a.skip_with_options(&e, &opts).map_err(ioe)?;
            continue;
        }
        let t = when(&e);
        let cur = name.clone();
        let res = write_entry_with(&target, o.overwrite, |w| {
            let mut s = Sink { inner: w, ctl, on: &mut |n| {
                done += n;
                progress(Progress { done: done.min(total), total, current: cur.clone() });
            } };
            a.read_to_with_options(&e, &mut s, &opts).map(|_| ()).map_err(ioe)
        })?;
        match res {
            Some((p, b)) => {
                crate::archive::mtime_set(&p, t);
                sum.files += 1;
                sum.bytes += b;
                sum.first_output.get_or_insert(p);
            }
            None => {
                sum.skipped += 1;
                a.skip_with_options(&e, &opts).map_err(ioe)?;
            }
        }
    }
    progress(Progress { done: total, total, current: String::new() });
    Ok(sum)
}

/// Like `write_entry`, but the bytes come from a function that writes into the file (the library pushes them).
fn write_entry_with(
    target: &Path,
    ow: crate::archive::Overwrite,
    fill: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> io::Result<Option<(std::path::PathBuf, u64)>> {
    let _ = write_entry; // (the pull version lives in archive.rs)
    if let Some(p) = target.parent() {
        fs::create_dir_all(p)?;
    }
    let target = if target.exists() {
        match ow {
            crate::archive::Overwrite::Skip => return Ok(None),
            crate::archive::Overwrite::Rename => crate::archive::unique_path(target),
            crate::archive::Overwrite::Replace => target.to_path_buf(),
        }
    } else {
        target.to_path_buf()
    };
    let f = File::create(&target)?;
    let mut w = io::BufWriter::with_capacity(256 * 1024, f);
    let r = fill(&mut w).and_then(|_| w.flush());
    match r {
        Ok(()) => {
            let len = fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
            Ok(Some((target, len)))
        }
        Err(e) => {
            drop(w);
            let _ = fs::remove_file(&target); // never leave half a file
            Err(e)
        }
    }
}
