//! The long tail: DMG, WIM, VHD/VHDX, SquashFS, RPM, DEB, CPIO, CHM, MSI, XAR/PKG and UDF-only ISO images, through
//! 7-Zip when it is installed. StellarZIP never downloads anything: if 7-Zip is not there it says so and where to get it.

use crate::archive::{clean_name, time_to_unix, wanted, Ctl, Entry, ExtractOpts, Listing, Overwrite, Progress, Summary};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Extension and the name shown for it.
pub const KINDS: &[(&str, &str)] = &[
    ("dmg", "DMG"),
    ("wim", "WIM"),
    ("swm", "WIM"),
    ("esd", "WIM"),
    ("vhd", "VHD"),
    ("vhdx", "VHDX"),
    ("vmdk", "VMDK"),
    ("squashfs", "SquashFS"),
    ("sfs", "SquashFS"),
    ("rpm", "RPM"),
    ("deb", "DEB"),
    ("cpio", "CPIO"),
    ("chm", "CHM"),
    ("msi", "MSI"),
    ("xar", "XAR"),
    ("pkg", "PKG"),
    ("udf", "UDF"),
    ("iso", "ISO"),
    ("img", "IMG"),
    ("lzma", "LZMA"),
    ("lz", "LZ"),
    ("lz4", "LZ4"),
    ("cramfs", "CramFS"),
    ("qcow2", "QCOW2"),
    ("nsis", "NSIS"),
    ("apfs", "APFS"),
    ("hfs", "HFS"),
    ("ntfs", "NTFS"),
    ("fat", "FAT"),
    ("ar", "AR"),
    ("a", "AR"),
];

pub fn kind_for(path: &Path) -> Option<u8> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    KINDS.iter().position(|(e, _)| *e == ext).map(|i| i as u8)
}

pub const MISSING: &str = "This format needs 7-Zip, a free program. Install it from 7-zip.org and open the file again.";

/// 7-Zip's command line program, if it is installed (STELLARZIP_7Z overrides, for testing).
pub fn find() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("STELLARZIP_7Z") {
        let p = PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    let names: &[&str] = if cfg!(windows) { &["7z.exe", "7zz.exe", "7za.exe"] } else { &["7zz", "7z", "7za", "7zr"] };
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for n in names {
                let c = dir.join(n);
                if c.is_file() {
                    return Some(c);
                }
            }
        }
    }
    let fixed: &[&str] = if cfg!(windows) {
        &["C:\\Program Files\\7-Zip\\7z.exe", "C:\\Program Files (x86)\\7-Zip\\7z.exe", "C:\\Program Files\\7-Zip-Zstandard\\7z.exe"]
    } else if cfg!(target_os = "macos") {
        &["/opt/homebrew/bin/7zz", "/usr/local/bin/7zz", "/opt/homebrew/bin/7z", "/usr/local/bin/7z"]
    } else {
        &["/usr/bin/7zz", "/usr/bin/7z", "/usr/local/bin/7zz", "/usr/bin/7za", "/snap/bin/7zz"]
    };
    fixed.iter().map(PathBuf::from).find(|p| p.is_file())
}

fn base(exe: &Path) -> Command {
    let mut c = Command::new(exe);
    c.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // no console window
    }
    c
}

fn parse_date(s: &str) -> Option<i64> {
    // "2024-02-29 13:05:00" (sometimes with fractions)
    let (d, t) = s.split_once(' ')?;
    let mut dp = d.split('-').map(|x| x.parse::<i64>().ok());
    let mut tp = t.split(':').map(|x| x.split('.').next().and_then(|v| v.parse::<i64>().ok()));
    let (y, m, dd) = (dp.next()??, dp.next()??, dp.next()??);
    let (h, mi, se) = (tp.next()??, tp.next()??, tp.next().flatten().unwrap_or(0));
    time_to_unix(y as i32, m as u32, dd as u32, h as u32, mi as u32, se as u32)
}

fn password_arg(password: Option<&str>) -> Option<String> {
    password.map(|p| format!("-p{}", p))
}

pub fn list(path: &Path, password: Option<&str>) -> Result<Listing, String> {
    let exe = find().ok_or_else(|| MISSING.to_string())?;
    let mut c = base(&exe);
    c.args(["l", "-slt", "-ba", "-bd", "-y", "-sccUTF-8"]);
    if let Some(p) = password_arg(password) {
        c.arg(p);
    }
    c.arg("--").arg(path);
    let out = c.output().map_err(|e| e.to_string())?;
    let err = String::from_utf8_lossy(&out.stderr);
    let l = parse_listing(&String::from_utf8_lossy(&out.stdout));
    if l.entries.is_empty() {
        let e = err.to_lowercase();
        return Err(if e.contains("password") || e.contains("encrypted") { "A password is needed".into() } else { first_line(&err).unwrap_or("7-Zip could not read this file").to_string() });
    }
    Ok(l)
}

fn first_line(s: &str) -> Option<&str> {
    s.lines().map(|l| l.trim()).find(|l| !l.is_empty() && !l.starts_with("ERROR:") || l.starts_with("ERROR: ")).map(|l| l.trim_start_matches("ERROR: "))
}

pub fn extract(path: &Path, o: &ExtractOpts, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<Summary> {
    let exe = find().ok_or_else(|| io::Error::other(MISSING))?;
    let l = list(path, o.password.as_deref()).map_err(io::Error::other)?;
    let chosen: Vec<&Entry> = l.entries.iter().filter(|e| wanted(&o.only, &e.path)).collect();
    let total: u64 = chosen.iter().map(|e| e.size).sum::<u64>().max(1);
    let files = chosen.iter().filter(|e| !e.is_dir).count() as u64;
    let bytes: u64 = chosen.iter().filter(|e| !e.is_dir).map(|e| e.size).sum();
    let mut c = base(&exe);
    c.args(["x", "-y", "-bsp1", "-bso0", "-bse0", "-sccUTF-8"]);
    c.arg(match o.overwrite {
        Overwrite::Rename => "-aou",
        Overwrite::Replace => "-aoa",
        Overwrite::Skip => "-aos",
    });
    let mut out_arg = std::ffi::OsString::from("-o");
    out_arg.push(&o.dest);
    c.arg(out_arg);
    if let Some(p) = password_arg(o.password.as_deref()) {
        c.arg(p);
    }
    c.arg("--").arg(path);
    for s in &o.only {
        c.arg(s);
    }
    c.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = c.spawn()?;
    let mut so = child.stdout.take().expect("piped");
    // 7-Zip writes "  42%" (and backspaces) to stdout: the number before the last '%' is the progress
    let mut buf = [0u8; 256];
    let mut digits = String::new();
    loop {
        if ctl.check().is_err() {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
        }
        let n = so.read(&mut buf)?;
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            match b {
                b'0'..=b'9' => digits.push(b as char),
                b'%' => {
                    if let Ok(p) = digits.parse::<u64>() {
                        progress(Progress { done: total * p.min(100) / 100, total, current: String::new() });
                    }
                    digits.clear();
                }
                _ => digits.clear(),
            }
        }
    }
    let st = child.wait()?;
    if !st.success() {
        return Err(io::Error::other(if o.password.is_some() { "Wrong password, or the file is damaged" } else { "7-Zip could not extract this file (a password may be needed)" }));
    }
    progress(Progress { done: total, total, current: String::new() });
    Ok(Summary { files, bytes, skipped: 0, first_output: None })
}

/// The blocks of `7z l -slt -ba`: "Key = Value" lines, one blank line between entries.
fn parse_listing(text: &str) -> Listing {
    let mut l = Listing::default();
    let (mut name, mut dir, mut size, mut packed, mut mtime, mut enc) = (String::new(), false, 0u64, 0u64, None, false);
    let flush = |name: &mut String, dir: &mut bool, size: &mut u64, packed: &mut u64, mtime: &mut Option<i64>, enc: &mut bool, l: &mut Listing| {
        if !name.is_empty() {
            l.encrypted |= *enc;
            l.entries.push(Entry { path: clean_name(name), is_dir: *dir, size: *size, packed: *packed, modified: *mtime, encrypted: *enc });
        }
        name.clear();
        *dir = false;
        *size = 0;
        *packed = 0;
        *mtime = None;
        *enc = false;
    };
    for line in text.lines() {
        if line.trim().is_empty() {
            flush(&mut name, &mut dir, &mut size, &mut packed, &mut mtime, &mut enc, &mut l);
            continue;
        }
        let Some((k, v)) = line.split_once(" = ") else { continue };
        match k {
            "Path" => name = v.to_string(),
            "Folder" => dir = v == "+",
            "Size" => size = v.parse().unwrap_or(0),
            "Packed Size" => packed = v.parse().unwrap_or(0),
            "Modified" => mtime = parse_date(v),
            "Encrypted" => enc = v == "+",
            _ => {}
        }
    }
    flush(&mut name, &mut dir, &mut size, &mut packed, &mut mtime, &mut enc, &mut l);
    l
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_7zip_lists() {
        let out = r"Path = Disk\Docs
Folder = +
Size = 0
Packed Size = 0
Modified = 2024-02-29 13:05:00
Encrypted = -

Path = Disk\Docs\a.txt
Folder = -
Size = 1234
Packed Size = 600
Modified = 2024-02-29 13:05:10.1234567
Encrypted = +

";
        let l = parse_listing(out);
        assert_eq!(l.entries.len(), 2);
        assert!(l.entries[0].is_dir && l.entries[0].path == "Disk/Docs");
        assert!(!l.entries[1].is_dir && l.entries[1].size == 1234 && l.entries[1].packed == 600 && l.entries[1].encrypted);
        assert!(l.encrypted);
        assert_eq!(crate::archive::format_date(l.entries[1].modified), "2024-02-29  13:05");
    }

    #[test]
    fn knows_the_extensions() {
        assert_eq!(kind_for(Path::new("a/b/Disk.DMG")).map(|i| KINDS[i as usize].1), Some("DMG"));
        assert!(kind_for(Path::new("notes.txt")).is_none());
    }

    /// Runs only where 7-Zip is installed (or STELLARZIP_7Z points to it); elsewhere it says it skipped.
    #[test]
    fn works_with_a_real_7zip() {
        if find().is_none() {
            println!("skipped: 7-Zip is not installed");
            return;
        }
        let fx = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.cab");
        let l = list(&fx, None).expect("list");
        assert!(l.entries.iter().any(|e| e.path == "proj/sub/deep/c.md" && !e.is_dir && e.size == 6), "{:?}", l.entries);
        let dest = std::env::temp_dir().join(format!("szip-7z-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dest);
        let o = ExtractOpts { dest: dest.clone(), password: None, overwrite: Overwrite::Rename, only: vec!["proj/sub".into()] };
        let mut last = 0;
        let sum = extract(&fx, &o, &Ctl::default(), &mut |p| last = p.done).expect("extract");
        assert_eq!(std::fs::read(dest.join("proj/sub/deep/c.md")).unwrap(), b"# deep");
        assert!(!dest.join("proj/a.txt").exists());
        assert_eq!(sum.files, 2);
        assert!(last > 0);
        let _ = std::fs::remove_dir_all(&dest);
        println!("ok 7-Zip: {}", find().unwrap().display());
    }
}
