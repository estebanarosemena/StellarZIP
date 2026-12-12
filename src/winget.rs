//! Installing a missing outside program (WinRAR, 7-Zip) with Windows' own package manager, only when the person asks.
//! The download is winget's: StellarZIP has no network code and only starts it.

#[cfg(windows)]
pub fn available() -> bool {
    run(&["--version"])
}

#[cfg(not(windows))]
pub fn available() -> bool {
    false
}

#[cfg(windows)]
pub fn install(id: &str) -> bool {
    run(&["install", "--id", id, "-e", "--silent", "--accept-source-agreements", "--accept-package-agreements"])
}

#[cfg(not(windows))]
pub fn install(_id: &str) -> bool {
    false
}

#[cfg(windows)]
fn run(args: &[&str]) -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("winget")
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(0x0800_0000)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
