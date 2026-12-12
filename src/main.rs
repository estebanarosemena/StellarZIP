#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod archive;
mod settings;
mod sound;
mod cli;
mod controller;
mod external;
mod iso;
mod legacy;
mod winget;
mod winrar;

use archive::Format;
use slint::winit_030::{winit, EventResult, WinitWindowAccessor};
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

slint::include_modules!();

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What the program was asked to do when it started (a double click, a context menu, a drag on the icon).
pub enum Launch {
    Empty,
    Archive(PathBuf),
    /// Extract next to the archive, as the context menu's "Extract here"
    ExtractHere(PathBuf),
    /// Extract into a folder named like the archive, as "Extract to a folder"
    ExtractFolder(PathBuf),
    Create(Vec<PathBuf>),
    /// Make the archive at once in this format, as "Compress to ZIP"
    Quick(Format, Vec<PathBuf>),
}

/// stellarzip [paths]            open an archive, or make one from the files
/// stellarzip --add [--collect] paths
/// stellarzip --quick ZIP [--collect] paths
/// stellarzip --extract-here archive | --extract-folder archive
fn parse_args() -> Launch {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return Launch::Empty;
    }
    let mode = args[0].clone();
    if mode == "--extract-here" || mode == "--extract-folder" {
        return match args.get(1).map(PathBuf::from).filter(|p| p.is_file()) {
            Some(p) if mode == "--extract-here" => Launch::ExtractHere(p),
            Some(p) => Launch::ExtractFolder(p),
            None => Launch::Empty,
        };
    }
    let mut quick: Option<Format> = None;
    let mut add = false;
    if mode == "--add" {
        add = true;
        args.remove(0);
    } else if mode == "--quick" && args.len() > 1 {
        quick = Some(Format::from_label(&args[1].to_ascii_uppercase()));
        args.drain(0..2);
    }
    let collect = args.first().is_some_and(|a| a == "--collect");
    if collect {
        args.remove(0);
    }
    let mut paths: Vec<PathBuf> = args.iter().map(PathBuf::from).filter(|p| p.exists()).collect();
    if collect {
        // one window for everything the person selected; the other processes leave
        let key = match quick {
            Some(f) => format!("quick-{}", f.label()),
            None => "add".to_string(),
        };
        match cli::collect(paths, &key) {
            Some(all) => paths = all,
            None => std::process::exit(0),
        }
    }
    match (quick, paths.len()) {
        (_, 0) => Launch::Empty,
        (Some(f), _) => Launch::Quick(f, paths),
        (None, 1) if !add && paths[0].is_file() && Format::detect(&paths[0]).is_some() => Launch::Archive(paths[0].clone()),
        _ => Launch::Create(paths),
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let launch = parse_args();
    let ui = App::new()?;
    let app = controller::Controller::new(&ui);
    app.start(launch);

    ui.show()?;
    // dropped files arrive as winit events; Slint has no file drop of its own
    {
        let weak = ui.as_weak();
        let ctl = app.clone();
        let pending: Rc<RefCell<Vec<PathBuf>>> = Rc::new(RefCell::new(vec![]));
        let timer = Rc::new(Timer::default());
        ui.window().on_winit_window_event(move |_, ev| {
            match ev {
                winit::event::WindowEvent::HoveredFile(_) => {
                    if let Some(u) = weak.upgrade() {
                        u.set_dragging(true);
                    }
                }
                winit::event::WindowEvent::HoveredFileCancelled => {
                    if let Some(u) = weak.upgrade() {
                        u.set_dragging(false);
                    }
                }
                winit::event::WindowEvent::DroppedFile(p) => {
                    if let Some(u) = weak.upgrade() {
                        u.set_dragging(false);
                    }
                    pending.borrow_mut().push(p.clone());
                    // several files arrive one by one: handle them together a moment later
                    let (pending, ctl) = (pending.clone(), ctl.clone());
                    timer.start(TimerMode::SingleShot, std::time::Duration::from_millis(90), move || {
                        let files: Vec<PathBuf> = pending.borrow_mut().drain(..).collect();
                        ctl.dropped(files);
                    });
                }
                _ => {}
            }
            EventResult::Propagate
        });
    }
    // development only: STELLARZIP_SNAPSHOT=<file.rgba> renders the window to a raw RGBA file and quits
    #[cfg(debug_assertions)]
    if let Some(path) = std::env::var_os("STELLARZIP_SNAPSHOT") {
        if std::env::var_os("STELLARZIP_SETTINGS").is_some() {
            ui.set_settings_open(true);
        }
        let weak = ui.as_weak();
        let ms: u64 = std::env::var("STELLARZIP_SNAPSHOT_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(1800);
        let t = Timer::default();
        t.start(TimerMode::SingleShot, std::time::Duration::from_millis(ms), move || {
            if let Some(u) = weak.upgrade() {
                match u.window().take_snapshot() {
                    Ok(buf) => {
                        let mut out = Vec::with_capacity(8 + buf.as_bytes().len());
                        out.extend_from_slice(&buf.width().to_le_bytes());
                        out.extend_from_slice(&buf.height().to_le_bytes());
                        out.extend_from_slice(buf.as_bytes());
                        let _ = std::fs::write(&path, out);
                    }
                    Err(e) => eprintln!("snapshot failed: {e}"),
                }
            }
            let _ = slint::quit_event_loop();
        });
        ui.run()?;
        return Ok(());
    }
    ui.run()?;
    app.finish();
    Ok(())
}
