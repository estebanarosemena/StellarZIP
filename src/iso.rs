//! ISO 9660 disc images, read directly: Joliet long names (what Windows and most tools write), Rock Ridge names
//! (Linux and macOS) and the plain 8.3 names as the last choice. UDF-only images (some modern Windows installers)
//! need 7-Zip, which `external.rs` uses when it is installed.

use crate::archive::{clean_name, safe_join, time_to_unix, wanted, write_entry, Ctl, Entry, ExtractOpts, Listing, Progress, Summary};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

const SECTOR: u64 = 2048;

/// "CD001" at the start of the 17th sector: what an ISO 9660 image has.
pub fn is_iso(path: &Path) -> bool {
    let Ok(mut f) = File::open(path) else { return false };
    let mut b = [0u8; 5];
    f.seek(SeekFrom::Start(0x8001)).is_ok() && f.read_exact(&mut b).is_ok() && &b == b"CD001"
}

fn bad(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.to_string())
}

fn u32le(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

struct Rec {
    name: String,
    is_dir: bool,
    lba: u32,
    len: u32,
    mtime: Option<i64>,
}

struct Disc {
    f: File,
    root: Vec<u8>, // the root directory record that is used
    joliet: bool,
}

fn open(path: &Path) -> io::Result<Disc> {
    let mut f = File::open(path)?;
    let mut primary: Option<Vec<u8>> = None;
    let mut joliet: Option<Vec<u8>> = None;
    let mut sector = [0u8; SECTOR as usize];
    for lba in 16..16 + 64u64 {
        f.seek(SeekFrom::Start(lba * SECTOR))?;
        if f.read(&mut sector)? < 190 || &sector[1..6] != b"CD001" {
            break;
        }
        match sector[0] {
            1 => primary = Some(sector[156..190].to_vec()),
            // a supplementary descriptor whose escape sequence is UCS-2 level 1, 2 or 3 is Joliet
            2 if matches!(&sector[88..91], b"%/@" | b"%/C" | b"%/E") => joliet = Some(sector[156..190].to_vec()),
            255 => break,
            _ => {}
        }
    }
    match (joliet, primary) {
        (Some(r), _) => Ok(Disc { f, root: r, joliet: true }),
        (None, Some(r)) => Ok(Disc { f, root: r, joliet: false }),
        _ => Err(bad("This is not an ISO 9660 disc image")),
    }
}

fn date(b: &[u8]) -> Option<i64> {
    if b.len() < 7 || b[1] == 0 {
        return None;
    }
    let t = time_to_unix(1900 + b[0] as i32, b[1] as u32, b[2] as u32, b[3] as u32, b[4] as u32, b[5] as u32)?;
    Some(t - (b[6] as i8 as i64) * 900) // the offset from UTC is in quarters of an hour
}

/// The Rock Ridge "NM" (alternate name) entries of a record's system use area.
fn rock_ridge_name(su: &[u8]) -> Option<String> {
    let mut name = Vec::new();
    let mut i = 0;
    while i + 4 <= su.len() {
        let len = su[i + 2] as usize;
        if len < 4 || i + len > su.len() {
            break;
        }
        if &su[i..i + 2] == b"NM" && len > 5 {
            name.extend_from_slice(&su[i + 5..i + len]);
        }
        i += len;
    }
    (!name.is_empty()).then(|| String::from_utf8_lossy(&name).to_string())
}

fn plain(id: &[u8]) -> String {
    let s = String::from_utf8_lossy(id).to_string();
    match s.rsplit_once(';') {
        Some((n, v)) if !v.is_empty() && v.chars().all(|c| c.is_ascii_digit()) => n.trim_end_matches('.').to_string(),
        _ => s,
    }
}

impl Disc {
    fn records(&mut self, lba: u32, len: u32) -> io::Result<Vec<Rec>> {
        if len as u64 > 64 * 1024 * 1024 {
            return Err(bad("A directory in this image is too large"));
        }
        let mut buf = vec![0u8; len as usize];
        self.f.seek(SeekFrom::Start(lba as u64 * SECTOR))?;
        self.f.read_exact(&mut buf)?;
        let mut out = vec![];
        let mut i = 0usize;
        while i < buf.len() {
            let rl = buf[i] as usize;
            if rl == 0 {
                i = (i / SECTOR as usize + 1) * SECTOR as usize; // records never straddle a sector
                continue;
            }
            if rl < 34 || i + rl > buf.len() {
                break;
            }
            let r = &buf[i..i + rl];
            let idl = r[32] as usize;
            if 33 + idl > rl {
                break;
            }
            let id = &r[33..33 + idl];
            i += rl;
            if idl == 1 && (id[0] == 0 || id[0] == 1) {
                continue; // "." and ".."
            }
            let name = if self.joliet {
                let u: Vec<u16> = id.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                String::from_utf16_lossy(&u).split(';').next().unwrap_or("").to_string()
            } else {
                let su_at = 33 + idl + if idl % 2 == 0 { 1 } else { 0 };
                rock_ridge_name(r.get(su_at..).unwrap_or(&[])).unwrap_or_else(|| plain(id))
            };
            if name.is_empty() {
                continue;
            }
            out.push(Rec { name, is_dir: r[25] & 2 != 0, lba: u32le(r, 2), len: u32le(r, 10), mtime: date(&r[18..25]) });
        }
        Ok(out)
    }

    /// Every file and folder, depth first; `f` returns false to stop.
    fn walk(&mut self, f: &mut dyn FnMut(&str, &Rec) -> io::Result<()>) -> io::Result<()> {
        let root = self.root.clone();
        let mut seen = HashSet::new();
        self.walk_dir(u32le(&root, 2), u32le(&root, 10), "", 0, &mut seen, f)
    }

    fn walk_dir(&mut self, lba: u32, len: u32, prefix: &str, depth: u32, seen: &mut HashSet<u32>, f: &mut dyn FnMut(&str, &Rec) -> io::Result<()>) -> io::Result<()> {
        if depth > 64 || !seen.insert(lba) {
            return Ok(()); // a loop or an absurd depth: a damaged or hostile image
        }
        for r in self.records(lba, len)? {
            let path = clean_name(&format!("{}/{}", prefix, r.name));
            f(&path, &r)?;
            if r.is_dir {
                self.walk_dir(r.lba, r.len, &path, depth + 1, seen, f)?;
            }
        }
        Ok(())
    }
}

pub fn list(path: &Path) -> Result<Listing, String> {
    let mut d = open(path).map_err(|e| e.to_string())?;
    let mut l = Listing::default();
    d.walk(&mut |name, r| {
        l.entries.push(Entry { path: name.to_string(), is_dir: r.is_dir, size: if r.is_dir { 0 } else { r.len as u64 }, packed: 0, modified: r.mtime, encrypted: false });
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    if l.entries.is_empty() {
        return Err("This disc image has no files this program can read (it may be UDF only).".into());
    }
    Ok(l)
}

pub fn extract(path: &Path, o: &ExtractOpts, ctl: &Ctl, progress: &mut dyn FnMut(Progress)) -> io::Result<Summary> {
    let mut d = open(path)?;
    let mut items: Vec<(String, u32, u32, bool, Option<i64>)> = vec![];
    d.walk(&mut |name, r| {
        items.push((name.to_string(), r.lba, r.len, r.is_dir, r.mtime));
        Ok(())
    })?;
    let total: u64 = items.iter().filter(|i| !i.3 && wanted(&o.only, &i.0)).map(|i| i.2 as u64).sum::<u64>().max(1);
    let mut sum = Summary::default();
    let mut done = 0u64;
    for (name, lba, len, is_dir, mtime) in items {
        ctl.check()?;
        if !wanted(&o.only, &name) {
            continue;
        }
        let Some(target) = safe_join(&o.dest, &name) else {
            sum.skipped += 1;
            continue;
        };
        if is_dir {
            fs::create_dir_all(&target)?;
            continue;
        }
        d.f.seek(SeekFrom::Start(lba as u64 * SECTOR))?;
        let mut r = (&mut d.f).take(len as u64);
        let cur = name.clone();
        match write_entry(&mut r, &target, o.overwrite, ctl, &mut |n| {
            done += n;
            progress(Progress { done: done.min(total), total, current: cur.clone() });
        })? {
            Some((p, b)) => {
                crate::archive::mtime_set(&p, mtime);
                sum.files += 1;
                sum.bytes += b;
                sum.first_output.get_or_insert(p);
            }
            None => sum.skipped += 1,
        }
    }
    progress(Progress { done: total, total, current: String::new() });
    Ok(sum)
}
