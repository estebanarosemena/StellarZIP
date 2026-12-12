//! Creating RAR archives. The RAR format is proprietary: nobody but its author may write it, so StellarZIP cannot.
//! What it can do is ask the person's own WinRAR (the command line program `Rar`, installed with WinRAR) to do it.
//! Nothing of WinRAR is bundled or downloaded; the option only exists when it is found, and the window says plainly
//! that an outside program is doing the work.

use crate::archive::{Ctl, Level, Progress};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// WinRAR's command line program, if it is installed (STELLARZIP_RAR overrides, for testing).
pub fn find() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("STELLARZIP_RAR") {
        let p = PathBuf::from(p);
        if p.is_file() {
            return Some(p);
        }
    }
    let names: &[&str] = if cfg!(windows) { &["Rar.exe", "rar.exe"] } else { &["rar"] };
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
        &["C:\\Program Files\\WinRAR\\Rar.exe", "C:\\Program Files (x86)\\WinRAR\\Rar.exe"]
    } else if cfg!(target_os = "macos") {
        &["/usr/local/bin/rar", "/opt/homebrew/bin/rar"]
    } else {
        &["/usr/bin/rar", "/usr/local/bin/rar"]
    };
    fixed.iter().map(PathBuf::from).find(|p| p.is_file())
}

pub fn create(
    inputs: &[PathBuf],
    out: &Path,
    level: Level,
    password: Option<&str>,
    total: u64,
    ctl: &Ctl,
    progress: &mut dyn FnMut(Progress),
) -> io::Result<()> {
    let exe = find().ok_or_else(|| io::Error::other("WinRAR was not found on this computer"))?;
    let mut c = Command::new(exe);
    c.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // no console window
    }
    c.args(["a", "-ma5", "-r", "-ep1", "-y", "-idc"]);
    c.arg(match level {
        Level::Store => "-m0",
        Level::Fast => "-m1",
        Level::Normal => "-m3",
        Level::Best => "-m5",
    });
    if let Some(p) = password {
        c.arg(format!("-hp{}", p)); // encrypts the names too, as 7Z does
    }
    c.arg("--").arg(out);
    for i in inputs {
        c.arg(i);
    }
    c.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = c.spawn()?;
    let mut so = child.stdout.take().expect("piped");
    // like 7-Zip, Rar writes "  42%" over itself: the number before a '%' is the progress. The last words are kept for errors.
    let mut buf = [0u8; 512];
    let mut digits = String::new();
    let mut tail: Vec<u8> = vec![];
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
        tail.extend_from_slice(&buf[..n]);
        if tail.len() > 2000 {
            tail.drain(..tail.len() - 2000);
        }
    }
    if !child.wait()?.success() {
        let text = String::from_utf8_lossy(&tail).to_string();
        let msg = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty() && !l.ends_with('%')).last().unwrap_or("WinRAR could not make the archive");
        return Err(io::Error::other(msg.to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::{self, CreateOpts, ExtractOpts, Format, Overwrite};

    /// Runs only where WinRAR is installed: StellarZIP asks it to make a RAR, then reads it back with its own reader.
    #[test]
    fn makes_a_rar_with_the_installed_winrar() {
        if find().is_none() {
            println!("skipped: WinRAR is not installed");
            return;
        }
        let dir = std::env::temp_dir().join(format!("szip-rar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src/sub")).unwrap();
        std::fs::write(dir.join("src/a.txt"), "alpha ".repeat(500)).unwrap();
        std::fs::write(dir.join("src/sub/b.txt"), "beta").unwrap();
        for pw in [None, Some("secret".to_string())] {
            let out = dir.join(if pw.is_some() { "locked.rar" } else { "plain.rar" });
            let o = CreateOpts { fmt: Format::WinRar, level: Level::Normal, password: pw.clone() };
            let sum = archive::create(&[dir.join("src")], &out, &o, &Ctl::default(), &mut |_| {}).expect("create");
            assert_eq!(sum.files, 2);
            let fmt = Format::detect(&out).expect("detect");
            assert!(matches!(fmt, Format::Legacy(_)));
            let l = archive::list(&out, fmt, pw.as_deref()).expect("list");
            assert!(l.entries.iter().any(|e| e.path.ends_with("sub/b.txt")), "{:?}", l.entries);
            let dest = dir.join(if pw.is_some() { "x2" } else { "x1" });
            let eo = ExtractOpts { dest: dest.clone(), password: pw.clone(), overwrite: Overwrite::Rename, only: vec![] };
            archive::extract(&out, fmt, &eo, &Ctl::default(), &mut |_| {}).expect("extract");
            assert_eq!(std::fs::read(dest.join("src/sub/b.txt")).unwrap(), b"beta");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
