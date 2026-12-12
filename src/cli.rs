//! Launching from the context menu: Explorer starts one process per selected file, and the people who selected
//! them want one window. The first process to arrive (the leader) waits a moment, gathers what the others left,
//! and opens a single window; the others leave without opening anything.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// `Some(all the paths)` for the leader, `None` for a process that only handed its path over.
pub fn collect(mine: Vec<PathBuf>, key: &str) -> Option<Vec<PathBuf>> {
    let dir = std::env::temp_dir().join("stellarzip-collect").join(key);
    if fs::create_dir_all(&dir).is_err() {
        return Some(mine); // no place to meet: just do our own
    }
    let lock = dir.join("leader.lock");
    // a leader that crashed: its lock is old
    if let Ok(age) = fs::metadata(&lock).and_then(|m| m.modified()).map(|t| SystemTime::now().duration_since(t).unwrap_or_default()) {
        if age > Duration::from_secs(10) {
            let _ = fs::remove_dir_all(&dir);
            let _ = fs::create_dir_all(&dir);
        }
    }
    let nanos = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let note = dir.join(format!("{}-{}.txt", std::process::id(), nanos));
    let text: String = mine.iter().map(|p| format!("{}\n", p.display())).collect();
    if fs::File::create(&note).and_then(|mut f| f.write_all(text.as_bytes())).is_err() {
        return Some(mine);
    }
    match fs::OpenOptions::new().write(true).create_new(true).open(&lock) {
        Err(_) => None, // somebody else leads
        Ok(_) => {
            std::thread::sleep(Duration::from_millis(700));
            let mut all: Vec<PathBuf> = vec![];
            if let Ok(rd) = fs::read_dir(&dir) {
                for e in rd.flatten() {
                    if e.path().extension().is_some_and(|x| x == "txt") {
                        if let Ok(t) = fs::read_to_string(e.path()) {
                            all.extend(t.lines().filter(|l| !l.is_empty()).map(PathBuf::from));
                        }
                    }
                }
            }
            let _ = fs::remove_dir_all(&dir);
            all.sort();
            all.dedup();
            Some(all)
        }
    }
}
