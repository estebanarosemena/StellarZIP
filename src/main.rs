#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod archive;
mod settings;
mod sound;
mod controller;
mod external;
mod iso;
mod legacy;

use archive::Format;
use slint::winit_030::{winit, EventResult, WinitWindowAccessor};
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

slint::include_modules!();

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What the program was asked to do when it started (a double click, a context menu, a drag on the icon).
enum Launch {
    Empty,
    Archive(PathBuf),
    ExtractHere(PathBuf),
    Create(Vec<PathBuf>),
}

fn parse_args() -> Launch {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return Launch::Empty;
    }
    if args[0] == "--extract-here" {
        return args.get(1).map(|p| Launch::ExtractHere(PathBuf::from(p))).unwrap_or(Launch::Empty);
    }
    let (add, rest) = if args[0] == "--add" { (true, &args[1..]) } else { (false, &args[..]) };
    let paths: Vec<PathBuf> = rest.iter().map(PathBuf::from).filter(|p| p.exists()).collect();
    match paths.len() {
        0 => Launch::Empty,
        1 if !add && paths[0].is_file() && Format::detect(&paths[0]).is_some() => Launch::Archive(paths[0].clone()),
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
