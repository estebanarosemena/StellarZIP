//! The glue between the window and the engine: one `Controller` per window (one process per window, as WinRAR).

use crate::archive::{self, format_date, format_size, Ctl, CreateOpts, ExtractOpts, Format, Level, Listing, Overwrite, Progress};
use crate::settings::{self, Settings};
use crate::sound::Sound;
use crate::{Cfg, Crumb, Launch, Pick, Row, Sfx, Star, VERSION};
use crate::App;
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

thread_local! {
    static CTL: RefCell<Option<Controller>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Empty,
    Archive,
    Create,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pending {
    None,
    Relist,
    Extract,
    Test,
    Edit,
}

struct ViewRow {
    path: String,
    is_dir: bool,
}

struct StarData {
    x: f32,
    y: f32,
    s: f32,
    base: f32,
    phase: f32,
    speed: f32,
    warm: bool,
}

struct State {
    cfg: Settings,
    stamp: Option<std::time::SystemTime>,
    sound: Sound,
    mode: Mode,
    // an open archive
    path: PathBuf,
    fmt: Format,
    listing: Listing,
    cwd: String,
    sort_col: i32,
    sort_desc: bool,
    filter: String,
    sel: HashSet<String>,
    anchor: Option<usize>,
    view: Vec<ViewRow>,
    password: Option<String>,
    dest: Option<PathBuf>,
    pending: Pending,
    /// What a locked archive's edit was going to do, kept while the password is asked: (files to add, entries to delete)
    edit: Option<(Vec<(PathBuf, String)>, Vec<String>)>,
    // a new archive
    picks: Vec<PathBuf>,
    out_dir: Option<PathBuf>,
    // jobs
    job: Option<Ctl>,
    fmt_override: Option<Format>,
    job_kind: &'static str,
    show: Option<PathBuf>,
    temp_dirs: Vec<PathBuf>,
    // sky
    stars: Vec<StarData>,
    star_size: (f32, f32),
    clock: f32,
}

struct Inner {
    ui: slint::Weak<App>,
    st: RefCell<State>,
    stars_model: Rc<VecModel<Star>>,
    toast_timer: Timer,
    sky_timer: Timer,
    sync_timer: Timer,
}

#[derive(Clone)]
pub struct Controller {
    inner: Rc<Inner>,
}

struct JobOut {
    text: String,
    show: Option<PathBuf>,
}

fn ss(s: impl Into<String>) -> SharedString {
    SharedString::from(s.into())
}

pub fn open_path(p: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer").arg(p).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}

pub fn reveal(p: &Path) {
    if p.is_dir() {
        open_path(&p.to_string_lossy());
        return;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", p.display())).spawn();
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg("-R").arg(p).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Some(d) = p.parent() {
        open_path(&d.to_string_lossy());
    }
}

fn kind_of(name: &str, is_dir: bool) -> &'static str {
    if is_dir {
        return "dir";
    }
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "ico" | "tif" | "tiff" | "heic" | "avif" => "image",
        "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "json" | "html" | "css" | "c" | "cpp" | "h" | "hpp" | "java" | "go" | "sh" | "bat" | "toml" | "yml" | "yaml" | "xml" | "lua" | "cs" | "php" | "rb" | "kt" | "swift" => "code",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "opus" | "wma" => "audio",
        "pdf" | "doc" | "docx" | "txt" | "md" | "rtf" | "odt" | "xls" | "xlsx" | "ppt" | "pptx" | "csv" => "doc",
        "zip" | "7z" | "rar" | "tar" | "gz" | "xz" | "bz2" | "zst" | "iso" | "cab" | "dmg" => "archive",
        _ => "file",
    }
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| p.to_string_lossy().to_string())
}

/// The archive's name without its extension (tar.gz and friends included).
fn archive_stem(p: &Path, fmt: Format) -> String {
    let name = file_name(p);
    let lower = name.to_ascii_lowercase();
    let dotted = format!(".{}", fmt.ext());
    if lower.ends_with(&dotted) {
        return name[..name.len() - dotted.len()].to_string();
    }
    for alt in [".tgz", ".txz", ".tbz2", ".tzst"] {
        if lower.ends_with(alt) {
            return name[..name.len() - alt.len()].to_string();
        }
    }
    p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or(name)
}

fn single_root(l: &Listing) -> bool {
    let mut root: Option<&str> = None;
    let mut nested = false;
    for e in &l.entries {
        let first = e.path.split('/').next().unwrap_or("");
        match root {
            None => root = Some(first),
            Some(r) if r != first => return false,
            _ => {}
        }
        if e.path.contains('/') || e.is_dir {
            nested = true;
        }
    }
    root.is_some() && nested
}

fn dir_size(p: &Path, budget: &mut u32) -> u64 {
    let Ok(md) = std::fs::metadata(p) else { return 0 };
    if md.is_file() {
        return md.len();
    }
    let mut t = 0;
    if let Ok(rd) = std::fs::read_dir(p) {
        for e in rd.flatten() {
            if *budget == 0 {
                break;
            }
            *budget -= 1;
            t += dir_size(&e.path(), budget);
        }
    }
    t
}

fn spawn_window(args: &[&std::ffi::OsStr]) {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).args(args).spawn();
    }
}

impl Controller {
    pub fn new(ui: &App) -> Controller {
        let cfg = Settings::load();
        let st = State {
            stamp: Settings::stamp(),
            cfg,
            sound: Sound::new(),
            mode: Mode::Empty,
            path: PathBuf::new(),
            fmt: Format::Zip,
            listing: Listing::default(),
            cwd: String::new(),
            sort_col: 0,
            sort_desc: false,
            filter: String::new(),
            sel: HashSet::new(),
            anchor: None,
            view: vec![],
            password: None,
            dest: None,
            pending: Pending::None,
            picks: vec![],
            out_dir: None,
            job: None,
            fmt_override: None,
            edit: None,
            job_kind: "",
            show: None,
            temp_dirs: vec![],
            stars: vec![],
            star_size: (0.0, 0.0),
            clock: 0.0,
        };
        let c = Controller {
            inner: Rc::new(Inner {
                ui: ui.as_weak(),
                st: RefCell::new(st),
                stars_model: Rc::new(VecModel::default()),
                toast_timer: Timer::default(),
                sky_timer: Timer::default(),
                sync_timer: Timer::default(),
            }),
        };
        CTL.with(|k| *k.borrow_mut() = Some(c.clone()));
        c.wire(ui);
        c.cfg_to_ui();
        c.apply_look();
        ui.set_version(ss(VERSION));
        ui.set_can_winget(crate::winget::available());
        ui.set_has_winrar(crate::winrar::find().is_some());
        ui.set_has_7zip(crate::external::find().is_some());
        if cfg!(windows) || crate::winrar::find().is_some() {
            let f: Vec<SharedString> = ["ZIP", "7Z", "RAR", "TAR.GZ", "TAR.XZ", "TAR.ZST", "TAR.BZ2"].iter().map(|x| ss(*x)).collect();
            ui.set_formats(ModelRc::new(VecModel::from(f)));
        }
        ui.set_stars(ModelRc::from(c.inner.stars_model.clone()));
        c.restore_window(ui);
        c.start_timers();
        c
    }

    fn ui(&self) -> App {
        self.inner.ui.upgrade().expect("window")
    }

    fn st(&self) -> std::cell::RefMut<'_, State> {
        self.inner.st.borrow_mut()
    }

    fn play(&self, name: &str) {
        let mut s = self.st();
        let cfg = s.cfg.clone();
        s.sound.play(&cfg, name, false);
    }

    fn toast(&self, msg: &str) {
        let ui = self.ui();
        ui.set_toast(ss(msg));
        let w = self.inner.ui.clone();
        self.inner.toast_timer.start(TimerMode::SingleShot, Duration::from_millis(2600), move || {
            if let Some(u) = w.upgrade() {
                u.set_toast(ss(""));
            }
        });
    }

    // ------------------------------------------------------------------------------------------ start-up

    pub fn start(&self, launch: Launch) {
        self.play("app_start");
        match launch {
            Launch::Empty => self.set_mode(Mode::Empty, false),
            Launch::Archive(p) => self.load_archive(p, None),
            Launch::ExtractHere(p) => {
                self.load_archive(p.clone(), None);
                if self.st().mode == Mode::Archive {
                    let parent = p.parent().map(|x| x.to_path_buf());
                    self.st().dest = parent;
                    self.extract();
                }
            }
            Launch::ExtractFolder(p) => {
                self.load_archive(p, None);
                if self.st().mode == Mode::Archive {
                    let dest = Self::dest_for_mode(&self.st(), "folder"); // asked for a folder, whatever the setting says
                    self.st().dest = Some(dest);
                    self.extract();
                }
            }
            Launch::Create(files) => self.add_picks(files),
            Launch::Quick(fmt, files) => {
                self.st().fmt_override = Some(fmt);
                self.add_picks(files);
                self.create();
            }
        }
    }

    pub fn finish(&self) {
        let dirs = std::mem::take(&mut self.st().temp_dirs);
        for d in dirs {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    fn restore_window(&self, ui: &App) {
        let s = self.st();
        if s.cfg.remember_window && s.cfg.window[2] > 200 && s.cfg.window[3] > 200 {
            let w = s.cfg.window;
            ui.window().set_size(slint::PhysicalSize::new(w[2] as u32, w[3] as u32));
            if w[0] > -10000 && w[1] > -10000 {
                ui.window().set_position(slint::PhysicalPosition::new(w[0], w[1]));
            }
        }
        drop(s);
        let w = self.inner.ui.clone();
        let me = self.clone();
        ui.window().on_close_requested(move || {
            if let Some(u) = w.upgrade() {
                let (p, sz) = (u.window().position(), u.window().size());
                let mut s = me.st();
                if s.cfg.remember_window && p.x > -10000 && sz.width > 200 {
                    // another window may have changed other settings meanwhile: save only the geometry on top of the file
                    let mut disk = Settings::load();
                    disk.window = [p.x, p.y, sz.width as i32, sz.height as i32];
                    disk.save();
                    s.cfg.window = disk.window;
                }
            }
            slint::CloseRequestResponse::HideWindow
        });
    }

    // ------------------------------------------------------------------------------------------ settings

    fn cfg_to_ui(&self) {
        let ui = self.ui();
        let s = self.st();
        let c = &s.cfg;
        let g = ui.global::<Cfg>();
        g.set_sounds(c.sounds);
        g.set_volume(c.volume);
        g.set_sound_ui(c.sound_ui);
        g.set_sound_alerts(c.sound_alerts);
        g.set_sound_tasks(c.sound_tasks);
        g.set_sound_system(c.sound_system);
        g.set_stars(c.stars);
        g.set_star_level(match c.star_count {
            0..=60 => 0,
            61..=120 => 1,
            _ => 2,
        });
        g.set_nebula(c.nebula);
        g.set_intensity(match c.intensity.as_str() {
            "min" => 0,
            "max" => 2,
            _ => 1,
        });
        g.set_lite(c.lite);
        g.set_overwrite(match c.overwrite.as_str() {
            "replace" => 1,
            "skip" => 2,
            _ => 0,
        });
        g.set_dest_mode(match c.dest_mode.as_str() {
            "here" => 1,
            "fixed" => 2,
            _ => 0,
        });
        g.set_dest_fixed(ss(c.dest_fixed.clone()));
        g.set_open_after_extract(c.open_after_extract);
        g.set_open_after_create(c.open_after_create);
        g.set_format(ss(c.format.clone()));
        g.set_level(c.level);
        g.set_delete_after_create(c.delete_after_create);
        g.set_remember_window(c.remember_window);
        ui.set_data_note(ss(format!(
            "StellarZIP has no account and sends nothing. Its settings are kept in {}.",
            settings::data_dir().display()
        )));
        ui.set_can_password(Format::from_label(&c.format).supports_password());
        ui.set_format_note(ss(format_note(&c.format)));
    }

    fn ui_to_cfg(&self) {
        let ui = self.ui();
        let g = ui.global::<Cfg>();
        let mut s = self.st();
        let c = &mut s.cfg;
        c.sounds = g.get_sounds();
        c.volume = g.get_volume();
        c.sound_ui = g.get_sound_ui();
        c.sound_alerts = g.get_sound_alerts();
        c.sound_tasks = g.get_sound_tasks();
        c.sound_system = g.get_sound_system();
        c.stars = g.get_stars();
        c.star_count = [50, 90, 160][g.get_star_level().clamp(0, 2) as usize];
        c.nebula = g.get_nebula();
        c.intensity = ["min", "normal", "max"][g.get_intensity().clamp(0, 2) as usize].into();
        c.lite = g.get_lite();
        c.overwrite = ["rename", "replace", "skip"][g.get_overwrite().clamp(0, 2) as usize].into();
        c.dest_mode = ["folder", "here", "fixed"][g.get_dest_mode().clamp(0, 2) as usize].into();
        c.dest_fixed = g.get_dest_fixed().to_string();
        c.open_after_extract = g.get_open_after_extract();
        c.open_after_create = g.get_open_after_create();
        c.format = g.get_format().to_string();
        c.level = g.get_level();
        c.delete_after_create = g.get_delete_after_create();
        c.remember_window = g.get_remember_window();
        // the geometry belongs to whichever window closed last, so keep what is on disk
        let disk_win = Settings::load().window;
        c.window = if c.window[2] > 0 { c.window } else { disk_win };
        c.save();
        s.stamp = Settings::stamp();
        drop(s);
        ui.set_can_password(Format::from_label(&g.get_format()).supports_password());
        ui.set_format_note(ss(format_note(&g.get_format())));
        if !Format::from_label(&g.get_format()).supports_password() {
            ui.set_password(ss(""));
        }
        self.apply_look();
    }

    /// Animation speed, the number of stars, the glow.
    fn apply_look(&self) {
        let ui = self.ui();
        let f = self.st().cfg.factor();
        ui.global::<crate::Theme>().set_f(f);
        self.rebuild_stars();
    }

    fn rebuild_stars(&self) {
        let mut s = self.st();
        let want = if !s.cfg.stars {
            0
        } else if s.cfg.lite {
            (s.cfg.star_count / 2) as usize
        } else {
            s.cfg.star_count as usize
        };
        if s.stars.len() != want {
            s.stars = (0..want)
                .map(|_| {
                    let big = fastrand::f32() < 0.12;
                    StarData {
                        x: fastrand::f32(),
                        y: fastrand::f32(),
                        s: if big { 2.4 } else { 1.0 + fastrand::f32() * 0.9 },
                        base: if big { 0.9 } else { 0.25 + fastrand::f32() * 0.5 },
                        phase: fastrand::f32() * 6.28,
                        speed: 0.0015 + fastrand::f32() * 0.004,
                        warm: fastrand::f32() < 0.15,
                    }
                })
                .collect();
        }
        s.star_size = (0.0, 0.0);
        drop(s);
        self.inner.stars_model.set_vec(vec![]);
        self.tick_sky(true);
    }

    fn tick_sky(&self, force: bool) {
        let ui = self.ui();
        let sf = ui.window().scale_factor();
        let sz = ui.window().size();
        let (w, h) = (sz.width as f32 / sf, sz.height as f32 / sf);
        let mut s = self.st();
        if !s.cfg.stars {
            drop(s);
            self.inner.stars_model.set_vec(vec![]);
            return;
        }
        let f = s.cfg.factor();
        let resized = (s.star_size.0 - w).abs() > 0.5 || (s.star_size.1 - h).abs() > 0.5;
        if f == 0.0 && !resized && !force {
            return;
        }
        let dt = 0.04 * f;
        s.clock += dt;
        let t = s.clock;
        let twinkle = !s.cfg.lite && f > 0.0;
        let drift = f / 1.0;
        for st in s.stars.iter_mut() {
            st.x -= st.speed * 0.04 * drift;
            st.y += st.speed * 0.012 * drift;
            if st.x < 0.0 {
                st.x += 1.0;
            }
            if st.y > 1.0 {
                st.y -= 1.0;
            }
        }
        s.star_size = (w, h);
        let rows: Vec<Star> = s
            .stars
            .iter()
            .map(|d| Star {
                x: d.x * w,
                y: d.y * h,
                s: d.s,
                o: if twinkle { d.base * (0.72 + 0.28 * (t * 1.6 + d.phase).sin()) } else { d.base },
                warm: d.warm,
            })
            .collect();
        drop(s);
        if self.inner.stars_model.row_count() == rows.len() {
            for (i, r) in rows.into_iter().enumerate() {
                self.inner.stars_model.set_row_data(i, r);
            }
        } else {
            self.inner.stars_model.set_vec(rows);
        }
    }

    fn start_timers(&self) {
        let me = self.clone();
        self.inner.sky_timer.start(TimerMode::Repeated, Duration::from_millis(40), move || me.tick_sky(false));
        // another window may have changed the settings
        let me = self.clone();
        self.inner.sync_timer.start(TimerMode::Repeated, Duration::from_millis(2000), move || {
            let stamp = Settings::stamp();
            let changed = {
                let s = me.st();
                stamp.is_some() && stamp != s.stamp
            };
            if changed {
                let fresh = Settings::load();
                {
                    let mut s = me.st();
                    s.stamp = stamp;
                    let geo = s.cfg.window;
                    s.cfg = fresh;
                    s.cfg.window = geo;
                }
                me.cfg_to_ui();
                me.apply_look();
            }
        });
    }

    // ------------------------------------------------------------------------------------------ wiring

    fn wire(&self, ui: &App) {
        macro_rules! on {
            ($setter:ident, $method:ident) => {{
                let me = self.clone();
                ui.$setter(move || me.$method());
            }};
        }
        on!(on_open_archive, pick_archive);
        on!(on_add_files, pick_files);
        on!(on_add_folder, pick_folder);
        on!(on_go_up, go_up);
        on!(on_extract, extract);
        on!(on_choose_dest, choose_dest);
        on!(on_test_archive, test_archive);
        on!(on_show_archive, show_archive);
        on!(on_create, create);
        on!(on_choose_out, choose_out);
        on!(on_job_cancel, job_cancel);
        on!(on_job_close, job_close);
        on!(on_job_show, job_show);
        on!(on_reset_settings, reset_settings);
        on!(on_archive_add, archive_add);
        on!(on_archive_delete, archive_delete);
        on!(on_delete_confirmed, delete_confirmed);
        on!(on_export_settings, export_settings);
        on!(on_import_settings, import_settings);
        ui.on_new_window(|| spawn_window(&[]));

        let me = self.clone();
        ui.on_row_clicked(move |i, ctrl, shift| me.row_clicked(i as usize, ctrl, shift));
        let me = self.clone();
        ui.on_row_open(move |i| me.row_open(i as usize));
        let me = self.clone();
        ui.on_crumb_clicked(move |i| me.crumb_clicked(i as usize));
        let me = self.clone();
        ui.on_sort_by(move |c| me.sort_by(c));
        let me = self.clone();
        ui.on_filter_changed(move |t| me.filter_changed(t.to_string()));
        let me = self.clone();
        ui.on_remove_pick(move |i| me.remove_pick(i as usize));
        let me = self.clone();
        ui.on_format_chosen(move |f| {
            me.ui().global::<Cfg>().set_format(f);
            me.ui_to_cfg();
        });
        let me = self.clone();
        ui.on_level_chosen(move |l| {
            me.ui().global::<Cfg>().set_level(l);
            me.ui_to_cfg();
        });
        let me = self.clone();
        ui.on_password_submit(move |t| me.password_submit(t.to_string()));
        let me = self.clone();
        ui.on_tool_install(move |t| me.install_tool(t.as_str()));

        let g = ui.global::<Cfg>();
        let me = self.clone();
        g.on_changed(move || me.ui_to_cfg());
        let me = self.clone();
        g.on_sample(move || {
            let mut s = me.st();
            let cfg = s.cfg.clone();
            s.sound.play(&cfg, "toast", true);
        });
        let me = self.clone();
        g.on_pick_fixed(move || {
            if let Some(d) = rfd::FileDialog::new().pick_folder() {
                me.ui().global::<Cfg>().set_dest_fixed(ss(d.to_string_lossy().to_string()));
                me.ui_to_cfg();
                me.refresh_dest();
            }
        });
        g.on_open_url(|u| open_path(&u));
        let me = self.clone();
        ui.global::<Sfx>().on_play(move |n| me.play(&n));
    }

    // ------------------------------------------------------------------------------------------ modes

    fn set_mode(&self, m: Mode, sound: bool) {
        let ui = self.ui();
        self.st().mode = m;
        ui.set_mode(ss(match m {
            Mode::Empty => "empty",
            Mode::Archive => "archive",
            Mode::Create => "create",
        }));
        ui.set_win_title(ss(match m {
            Mode::Archive => format!("{} - StellarZIP", file_name(&self.st().path)),
            Mode::Create => "New archive - StellarZIP".to_string(),
            Mode::Empty => "StellarZIP".to_string(),
        }));
        if sound {
            let mut s = self.st();
            let cfg = s.cfg.clone();
            s.sound.navigate(&cfg);
        }
    }

    /// Files dropped on the window, or handed to it.
    pub fn dropped(&self, files: Vec<PathBuf>) {
        if files.is_empty() {
            return;
        }
        let mode = self.st().mode;
        let single_archive = files.len() == 1 && files[0].is_file() && Format::detect(&files[0]).is_some();
        match mode {
            Mode::Empty if single_archive => self.load_archive(files[0].clone(), None),
            Mode::Archive if !single_archive && self.st().fmt.can_modify() => {
                // an archive that can be changed takes the files in, into the folder being shown
                self.add_into_archive(files);
            }
            Mode::Archive => {
                // this window belongs to its archive: the new files get a window of their own
                if single_archive {
                    spawn_window(&[files[0].as_os_str()]);
                } else {
                    let mut args: Vec<&std::ffi::OsStr> = vec![std::ffi::OsStr::new("--add")];
                    args.extend(files.iter().map(|f| f.as_os_str()));
                    spawn_window(&args);
                }
            }
            _ => self.add_picks(files),
        }
    }

    // ------------------------------------------------------------------------------------------ opening an archive

    fn pick_archive(&self) {
        if let Some(p) = rfd::FileDialog::new().set_title("Open an archive").pick_file() {
            if self.st().mode == Mode::Empty {
                self.load_archive(p, None);
            } else {
                spawn_window(&[p.as_os_str()]);
            }
        }
    }

    fn load_archive(&self, path: PathBuf, password: Option<String>) {
        let Some(fmt) = Format::detect(&path) else {
            self.toast("StellarZIP can't open this kind of file");
            self.play("unavailable");
            return;
        };
        match archive::list(&path, fmt, password.as_deref()) {
            Ok(l) => {
                {
                    let mut s = self.st();
                    s.path = path;
                    s.fmt = fmt;
                    s.listing = l;
                    s.cwd.clear();
                    s.filter.clear();
                    s.sel.clear();
                    s.anchor = None;
                    s.dest = None;
                    s.password = password;
                    s.sort_col = 0;
                    s.sort_desc = false;
                }
                let ui = self.ui();
                ui.set_filter(ss(""));
                self.set_mode(Mode::Archive, true);
                self.refresh_view();
                self.refresh_meta();
            }
            Err(e) => {
                if fmt.may_hide_names() && password.is_none() && e.to_lowercase().contains("password") || (fmt == Format::SevenZ || matches!(fmt, Format::Legacy(_))) && password.is_none() {
                    // a 7z with its names hidden asks for the password before it can even be listed
                    {
                        let mut s = self.st();
                        s.path = path;
                        s.fmt = fmt;
                        s.pending = Pending::Relist;
                    }
                    self.ask_password();
                } else {
                    if e == crate::external::MISSING {
                        // not an error of the file: the person needs to know what to install
                        self.ui().set_ask_tool(ss("7zip"));
                        self.play("unavailable");
                    } else {
                        self.toast(&format!("Couldn't open it: {}", e));
                        self.play("error");
                    }
                }
            }
        }
    }

    /// Asks winget to install a missing outside program, after the person pressed the button. The download is winget's;
    /// StellarZIP only starts it and says how it went.
    fn install_tool(&self, which: &str) {
        let (id, name) = if which == "winrar" { ("RARLab.WinRAR", "WinRAR") } else { ("7zip.7zip", "7-Zip") };
        self.toast(&format!("Installing {}...", name));
        std::thread::spawn(move || {
            let ok = crate::winget::install(id);
            let _ = slint::invoke_from_event_loop(move || {
                CTL.with(|c| {
                    if let Some(c) = c.borrow().clone() {
                        if let Some(ui) = c.inner.ui.upgrade() {
                            ui.set_has_winrar(crate::winrar::find().is_some());
                            ui.set_has_7zip(crate::external::find().is_some());
                        }
                        c.toast(&if ok { format!("{} is installed. Try again", name) } else { format!("Could not install {}. Install it by hand", name) });
                        c.play(if ok { "success" } else { "error" });
                    }
                });
            });
        });
    }

    fn ask_password(&self) {
        let ui = self.ui();
        ui.set_ask_text(ss(""));
        ui.set_ask_password(true);
        self.play("dropdown");
    }

    fn password_submit(&self, t: String) {
        let ui = self.ui();
        ui.set_ask_password(false);
        ui.set_ask_text(ss(""));
        if t.is_empty() {
            return;
        }
        let pending = std::mem::replace(&mut self.st().pending, Pending::None);
        match pending {
            Pending::Relist => {
                let p = self.st().path.clone();
                self.load_archive(p, Some(t));
            }
            Pending::Extract => {
                self.st().password = Some(t);
                self.extract();
            }
            Pending::Test => {
                self.st().password = Some(t);
                self.test_archive();
            }
            Pending::Edit => {
                self.st().password = Some(t);
                if let Some((a, r)) = self.st().edit.take() {
                    self.modify(a, r);
                }
            }
            Pending::None => {}
        }
    }

    fn refresh_meta(&self) {
        let ui = self.ui();
        let s = self.st();
        let files: Vec<_> = s.listing.entries.iter().filter(|e| !e.is_dir).collect();
        let total: u64 = files.iter().map(|e| e.size).sum();
        let on_disk = std::fs::metadata(&s.path).map(|m| m.len()).unwrap_or(0);
        let mut meta = format!("{} files · {} · {} on disk", files.len(), format_size(total), format_size(on_disk));
        if total > on_disk && on_disk > 0 {
            let pct = ((1.0 - on_disk as f64 / total as f64) * 100.0).round() as i64;
            if pct >= 1 {
                meta.push_str(&format!(" · {}% smaller", pct));
            }
        }
        ui.set_archive_name(ss(file_name(&s.path)));
        ui.set_archive_format(ss(s.fmt.label()));
        ui.set_archive_locked(s.listing.encrypted || s.password.is_some());
        ui.set_can_modify(s.fmt.can_modify());
        ui.set_archive_meta(ss(meta));
        drop(s);
        self.refresh_dest();
    }

    fn default_dest(s: &State) -> PathBuf {
        Self::dest_for_mode(s, &s.cfg.dest_mode)
    }

    fn dest_for_mode(s: &State, mode: &str) -> PathBuf {
        let parent = s.path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let single = matches!(s.fmt, Format::Gz | Format::Xz | Format::Bz2 | Format::Zst);
        match mode {
            "here" => parent,
            "fixed" if !s.cfg.dest_fixed.is_empty() => PathBuf::from(&s.cfg.dest_fixed),
            _ if single || single_root(&s.listing) => parent,
            _ => parent.join(archive_stem(&s.path, s.fmt)),
        }
    }

    fn refresh_dest(&self) {
        let ui = self.ui();
        let s = self.st();
        if s.mode != Mode::Archive {
            return;
        }
        let d = s.dest.clone().unwrap_or_else(|| Self::default_dest(&s));
        ui.set_dest_text(ss(d.to_string_lossy().to_string()));
    }

    // ------------------------------------------------------------------------------------------ browsing

    fn refresh_view(&self) {
        let ui = self.ui();
        let mut s = self.st();
        let prefix = if s.cwd.is_empty() { String::new() } else { format!("{}/", s.cwd) };
        let filter = s.filter.to_lowercase();

        struct Item {
            name: String,
            path: String,
            is_dir: bool,
            size: u64,
            packed: u64,
            date: Option<i64>,
        }
        let mut items: Vec<Item> = vec![];
        if filter.is_empty() {
            let mut dirs: HashMap<String, usize> = HashMap::new();
            for e in &s.listing.entries {
                let Some(rest) = e.path.strip_prefix(&prefix) else { continue };
                if rest.is_empty() {
                    continue;
                }
                match rest.split_once('/') {
                    Some((seg, _)) => {
                        let idx = *dirs.entry(seg.to_string()).or_insert_with(|| {
                            items.push(Item { name: seg.to_string(), path: format!("{}{}", prefix, seg), is_dir: true, size: 0, packed: 0, date: None });
                            items.len() - 1
                        });
                        if !e.is_dir {
                            items[idx].size += e.size;
                            items[idx].packed += e.packed;
                        }
                        if e.modified > items[idx].date {
                            items[idx].date = e.modified;
                        }
                    }
                    None if e.is_dir => {
                        dirs.entry(rest.to_string()).or_insert_with(|| {
                            items.push(Item { name: rest.to_string(), path: e.path.clone(), is_dir: true, size: 0, packed: 0, date: e.modified });
                            items.len() - 1
                        });
                    }
                    None => items.push(Item { name: rest.to_string(), path: e.path.clone(), is_dir: false, size: e.size, packed: e.packed, date: e.modified }),
                }
            }
        } else {
            for e in &s.listing.entries {
                if e.path.to_lowercase().contains(&filter) && e.path.starts_with(&prefix) {
                    items.push(Item { name: e.path[prefix.len()..].to_string(), path: e.path.clone(), is_dir: e.is_dir, size: e.size, packed: e.packed, date: e.modified });
                }
            }
        }
        let (col, desc) = (s.sort_col, s.sort_desc);
        items.sort_by(|a, b| {
            let dir = b.is_dir.cmp(&a.is_dir);
            if dir != std::cmp::Ordering::Equal {
                return dir;
            }
            let o = match col {
                1 => a.size.cmp(&b.size),
                2 => a.packed.cmp(&b.packed),
                3 => a.date.cmp(&b.date),
                _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            };
            if desc { o.reverse() } else { o }
        });

        let rows: Vec<Row> = items
            .iter()
            .map(|i| Row {
                name: ss(i.name.clone()),
                path: ss(i.path.clone()),
                is_dir: i.is_dir,
                size: ss(if i.is_dir && i.size == 0 { String::new() } else { format_size(i.size) }),
                packed: ss(if i.packed > 0 { format_size(i.packed) } else { String::new() }),
                date: ss(format_date(i.date)),
                selected: s.sel.contains(&i.path),
                kind: ss(kind_of(&i.name, i.is_dir)),
            })
            .collect();
        s.view = items.iter().map(|i| ViewRow { path: i.path.clone(), is_dir: i.is_dir }).collect();

        let mut crumbs = vec![Crumb { name: ss(file_name(&s.path)) }];
        if !s.cwd.is_empty() {
            crumbs.extend(s.cwd.split('/').map(|c| Crumb { name: ss(c) }));
        }
        let (sel_n, sel_size) = {
            let mut n = 0;
            let mut sz = 0;
            for e in &s.listing.entries {
                if !e.is_dir && s.sel.iter().any(|p| e.path == *p || e.path.starts_with(&format!("{}/", p))) {
                    n += 1;
                    sz += e.size;
                }
            }
            (n, sz)
        };
        let text = if s.sel.is_empty() {
            format!("{} items here · everything will be extracted", rows.len())
        } else {
            format!("{} selected · {} files · {}", s.sel.len(), sel_n, format_size(sel_size))
        };
        let has_sel = !s.sel.is_empty();
        drop(s);
        ui.set_rows(ModelRc::new(VecModel::from(rows)));
        ui.set_crumbs(ModelRc::new(VecModel::from(crumbs)));
        ui.set_selection_text(ss(text));
        ui.set_has_selection(has_sel);
    }

    fn row_clicked(&self, i: usize, ctrl: bool, shift: bool) {
        {
            let mut s = self.st();
            let Some(path) = s.view.get(i).map(|r| r.path.clone()) else { return };
            if shift && s.anchor.is_some() {
                let a = s.anchor.unwrap().min(s.view.len().saturating_sub(1));
                let (lo, hi) = (a.min(i), a.max(i));
                if !ctrl {
                    s.sel.clear();
                }
                let paths: Vec<String> = s.view[lo..=hi].iter().map(|r| r.path.clone()).collect();
                s.sel.extend(paths);
            } else if ctrl {
                if !s.sel.remove(&path) {
                    s.sel.insert(path);
                }
                s.anchor = Some(i);
            } else {
                let only = s.sel.len() == 1 && s.sel.contains(&path);
                s.sel.clear();
                if !only {
                    s.sel.insert(path);
                }
                s.anchor = Some(i);
            }
        }
        self.refresh_view();
    }

    fn row_open(&self, i: usize) {
        let (path, is_dir) = {
            let s = self.st();
            match s.view.get(i) {
                Some(r) => (r.path.clone(), r.is_dir),
                None => return,
            }
        };
        if is_dir {
            {
                let mut s = self.st();
                s.cwd = path;
                s.sel.clear();
                s.anchor = None;
                s.filter.clear();
            }
            self.ui().set_filter(ss(""));
            self.play("tab_switch");
            self.refresh_view();
        } else {
            self.open_inside(path);
        }
    }

    /// Double click on a file: unpack just that file to a temporary folder and open it with the system's program.
    fn open_inside(&self, path: String) {
        let (src, fmt, pw, ow) = {
            let s = self.st();
            (s.path.clone(), s.fmt, s.password.clone(), s.cfg.overwrite.clone())
        };
        let _ = ow;
        if self.st().listing.encrypted && pw.is_none() {
            self.st().pending = Pending::Extract;
            self.ask_password();
            return;
        }
        let tmp = std::env::temp_dir().join(format!("stellarzip-{}-open", std::process::id()));
        self.st().temp_dirs.push(tmp.clone());
        self.toast("Opening…");
        let w = self.inner.ui.clone();
        std::thread::spawn(move || {
            let opts = ExtractOpts { dest: tmp, password: pw, overwrite: Overwrite::Rename, only: vec![path] };
            let r = archive::extract(&src, fmt, &opts, &Ctl::default(), &mut |_| {});
            let _ = slint::invoke_from_event_loop(move || {
                CTL.with(|c| {
                    if let Some(c) = c.borrow().clone() {
                        match r {
                            Ok(sum) => {
                                if let Some(p) = sum.first_output {
                                    open_path(&p.to_string_lossy());
                                }
                            }
                            Err(e) => {
                                c.toast(&format!("Couldn't open it: {}", e));
                                c.play("error");
                            }
                        }
                    }
                });
                let _ = w;
            });
        });
    }

    fn go_up(&self) {
        {
            let mut s = self.st();
            if s.cwd.is_empty() {
                return;
            }
            s.cwd = match s.cwd.rsplit_once('/') {
                Some((p, _)) => p.to_string(),
                None => String::new(),
            };
            s.sel.clear();
            s.filter.clear();
        }
        self.ui().set_filter(ss(""));
        self.play("tab_switch");
        self.refresh_view();
    }

    fn crumb_clicked(&self, i: usize) {
        {
            let mut s = self.st();
            let parts: Vec<String> = s.cwd.split('/').filter(|x| !x.is_empty()).map(String::from).collect();
            s.cwd = parts.into_iter().take(i).collect::<Vec<_>>().join("/");
            s.sel.clear();
            s.filter.clear();
        }
        self.ui().set_filter(ss(""));
        self.play("tab_switch");
        self.refresh_view();
    }

    fn sort_by(&self, c: i32) {
        {
            let mut s = self.st();
            if s.sort_col == c {
                s.sort_desc = !s.sort_desc;
            } else {
                s.sort_col = c;
                s.sort_desc = false;
            }
            let (col, desc) = (s.sort_col, s.sort_desc);
            drop(s);
            let ui = self.ui();
            ui.set_sort_col(col);
            ui.set_sort_desc(desc);
        }
        self.refresh_view();
    }

    fn filter_changed(&self, t: String) {
        self.st().filter = t;
        self.refresh_view();
    }

    fn show_archive(&self) {
        let p = self.st().path.clone();
        reveal(&p);
    }

    fn choose_dest(&self) {
        let start = self.st().path.parent().map(|p| p.to_path_buf());
        let mut d = rfd::FileDialog::new().set_title("Extract to");
        if let Some(s) = start {
            d = d.set_directory(s);
        }
        if let Some(p) = d.pick_folder() {
            self.st().dest = Some(p);
            self.refresh_dest();
        }
    }

    // ------------------------------------------------------------------------------------------ jobs

    fn run_job<F>(&self, kind: &'static str, title: &str, first: &str, work: F)
    where
        F: FnOnce(&Ctl, &mut dyn FnMut(Progress)) -> Result<JobOut, String> + Send + 'static,
    {
        if self.st().job.is_some() {
            return;
        }
        let ctl = Ctl::default();
        {
            let mut s = self.st();
            s.job = Some(ctl.clone());
            s.job_kind = kind;
            s.show = None;
        }
        let ui = self.ui();
        ui.set_job_title(ss(title));
        ui.set_job_current(ss(first));
        ui.set_job_detail(ss(""));
        ui.set_job_progress(0.0);
        ui.set_job("running".into());
        self.play("scan_start");
        let w = self.inner.ui.clone();
        std::thread::spawn(move || {
            let start = Instant::now();
            let mut last = Instant::now() - Duration::from_secs(1);
            let mut prog = |p: Progress| {
                if last.elapsed() < Duration::from_millis(45) && p.done < p.total {
                    return;
                }
                last = Instant::now();
                let el = start.elapsed().as_secs_f64().max(0.05);
                let speed = (p.done as f64 / el) as u64;
                let frac = if p.total > 0 { (p.done as f64 / p.total as f64).min(1.0) as f32 } else { 0.0 };
                let detail = format!("{} of {} · {}/s", format_size(p.done), format_size(p.total), format_size(speed));
                let w = w.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(u) = w.upgrade() {
                        u.set_job_progress(frac);
                        if !p.current.is_empty() {
                            u.set_job_current(ss(p.current));
                        }
                        u.set_job_detail(ss(detail));
                    }
                });
            };
            let r = work(&ctl, &mut prog);
            let _ = slint::invoke_from_event_loop(move || {
                CTL.with(|c| {
                    if let Some(c) = c.borrow().clone() {
                        c.job_finished(r);
                    }
                });
            });
        });
    }

    fn job_finished(&self, r: Result<JobOut, String>) {
        let kind = {
            let mut s = self.st();
            s.job = None;
            s.job_kind
        };
        let ui = self.ui();
        match r {
            Ok(out) => {
                ui.set_job_title(ss(match kind {
                    "create" => "Archive created",
                    "test" => "Test finished",
                    "modify" => "Archive updated",
                    _ => "Extracted",
                }));
                ui.set_job_result(ss(out.text));
                ui.set_job_can_show(out.show.is_some());
                ui.set_job("done".into());
                self.play("success");
                let open = {
                    let mut s = self.st();
                    s.show = out.show.clone();
                    match kind {
                        "extract" => s.cfg.open_after_extract,
                        "create" => s.cfg.open_after_create,
                        _ => false,
                    }
                };
                if open {
                    if let Some(p) = out.show {
                        reveal(&p);
                    }
                }
                if kind == "modify" {
                    // show what the archive holds now, in the same folder
                    let (path, pw, cwd) = {
                        let mut s = self.st();
                        s.edit = None;
                        (s.path.clone(), s.password.clone(), s.cwd.clone())
                    };
                    self.load_archive(path, pw);
                    let exists = cwd.is_empty() || self.st().listing.entries.iter().any(|e| e.is_dir && e.path == cwd);
                    if exists {
                        self.st().cwd = cwd;
                        self.refresh_view();
                    }
                }
            }
            Err(e) if archive::is_cancel(&e) => {
                ui.set_job("idle".into());
                self.toast("Stopped");
                self.play("undo");
            }
            Err(e) => {
                let wrong_pw = e.to_lowercase().contains("password") && self.st().password.is_some() && kind != "create";
                if wrong_pw || (e.to_lowercase().contains("password") && kind != "create") {
                    ui.set_job("idle".into());
                    {
                        let mut s = self.st();
                        s.password = None;
                        s.pending = match kind {
                            "test" => Pending::Test,
                            "modify" => Pending::Edit,
                            _ => Pending::Extract,
                        };
                    }
                    self.toast("That password didn't work");
                    self.play("unavailable");
                    self.ask_password();
                } else {
                    ui.set_job_title(ss("It didn't work"));
                    ui.set_job_result(ss(e));
                    ui.set_job_can_show(false);
                    ui.set_job("error".into());
                    self.play("error");
                }
            }
        }
    }

    fn job_cancel(&self) {
        if let Some(j) = &self.st().job {
            j.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    fn job_close(&self) {
        self.ui().set_job("idle".into());
        self.play("panel_close");
    }

    fn job_show(&self) {
        if let Some(p) = self.st().show.clone() {
            reveal(&p);
        }
    }

    fn extract(&self) {
        let (src, fmt, pw, dest, ow, only, locked) = {
            let s = self.st();
            if s.mode != Mode::Archive {
                return;
            }
            let ow = match s.cfg.overwrite.as_str() {
                "replace" => Overwrite::Replace,
                "skip" => Overwrite::Skip,
                _ => Overwrite::Rename,
            };
            let dest = s.dest.clone().unwrap_or_else(|| Self::default_dest(&s));
            (s.path.clone(), s.fmt, s.password.clone(), dest, ow, s.sel.iter().cloned().collect::<Vec<_>>(), s.listing.encrypted)
        };
        if locked && pw.is_none() {
            self.st().pending = Pending::Extract;
            self.ask_password();
            return;
        }
        let show = dest.clone();
        self.run_job("extract", "Extracting", &file_name(&src), move |ctl, prog| {
            let opts = ExtractOpts { dest, password: pw, overwrite: ow, only };
            let s = archive::extract(&src, fmt, &opts, ctl, prog)?;
            let mut text = format!("{} files · {}", s.files, format_size(s.bytes));
            if s.skipped > 0 {
                text.push_str(&format!(" · {} skipped", s.skipped));
            }
            Ok(JobOut { text, show: Some(show) })
        });
    }

    // ------------------------------------------------------------------------------------------ changing an archive

    fn archive_add(&self) {
        if !self.st().fmt.can_modify() {
            return;
        }
        if let Some(f) = rfd::FileDialog::new().set_title("Add to the archive").pick_files() {
            self.add_into_archive(f);
        }
    }

    fn add_into_archive(&self, files: Vec<PathBuf>) {
        let cwd = self.st().cwd.clone();
        self.modify(files.into_iter().map(|f| (f, cwd.clone())).collect(), vec![]);
    }

    fn archive_delete(&self) {
        let (n, can) = {
            let s = self.st();
            (s.sel.len(), s.fmt.can_modify())
        };
        if n == 0 || !can {
            return;
        }
        let ui = self.ui();
        ui.set_delete_text(ss(if n == 1 { "Delete 1 item from the archive?".to_string() } else { format!("Delete {} items from the archive?", n) }));
        ui.set_ask_delete(true);
        self.play("dropdown");
    }

    fn delete_confirmed(&self) {
        let sel: Vec<String> = self.st().sel.iter().cloned().collect();
        self.modify(vec![], sel);
    }

    fn modify(&self, add: Vec<(PathBuf, String)>, remove: Vec<String>) {
        let (src, fmt, pw, level, locked) = {
            let s = self.st();
            if s.mode != Mode::Archive || !s.fmt.can_modify() || s.job.is_some() {
                return;
            }
            (s.path.clone(), s.fmt, s.password.clone(), Level::from_index(s.cfg.level), s.listing.encrypted)
        };
        if add.is_empty() && remove.is_empty() {
            return;
        }
        if locked && pw.is_none() {
            let mut s = self.st();
            s.edit = Some((add, remove));
            s.pending = Pending::Edit;
            drop(s);
            self.ask_password();
            return;
        }
        self.st().edit = Some((add.clone(), remove.clone()));
        self.run_job("modify", "Updating", &file_name(&src), move |ctl, prog| {
            let s = archive::modify(&src, fmt, pw.as_deref(), level, &add, &remove, ctl, prog)?;
            Ok(JobOut { text: format!("{} files · {}", s.files, format_size(s.bytes)), show: None })
        });
    }

    fn test_archive(&self) {
        let (src, fmt, pw, locked) = {
            let s = self.st();
            (s.path.clone(), s.fmt, s.password.clone(), s.listing.encrypted)
        };
        if locked && pw.is_none() {
            self.st().pending = Pending::Test;
            self.ask_password();
            return;
        }
        self.run_job("test", "Testing", &file_name(&src), move |ctl, prog| {
            let n = archive::test(&src, fmt, pw.as_deref(), ctl, prog)?;
            Ok(JobOut { text: format!("All {} files are fine.", n), show: None })
        });
    }

    // ------------------------------------------------------------------------------------------ creating

    fn pick_files(&self) {
        if let Some(f) = rfd::FileDialog::new().set_title("Add files").pick_files() {
            self.add_to_create(f);
        }
    }

    fn pick_folder(&self) {
        if let Some(f) = rfd::FileDialog::new().set_title("Add a folder").pick_folder() {
            self.add_to_create(vec![f]);
        }
    }

    /// From the empty page this window becomes the creator; from an archive the files get a window of their own.
    fn add_to_create(&self, files: Vec<PathBuf>) {
        if self.st().mode == Mode::Archive {
            let mut args: Vec<&std::ffi::OsStr> = vec![std::ffi::OsStr::new("--add")];
            args.extend(files.iter().map(|f| f.as_os_str()));
            spawn_window(&args);
        } else {
            self.add_picks(files);
        }
    }

    fn add_picks(&self, files: Vec<PathBuf>) {
        {
            let mut s = self.st();
            for f in files {
                if f.exists() && !s.picks.contains(&f) {
                    s.picks.push(f);
                }
            }
            if s.picks.is_empty() {
                return;
            }
            if s.out_dir.is_none() {
                s.out_dir = s.picks[0].parent().map(|p| p.to_path_buf());
            }
        }
        let ui = self.ui();
        if ui.get_out_name().is_empty() {
            let s = self.st();
            let name = if s.picks.len() == 1 {
                s.picks[0].file_stem().map(|x| x.to_string_lossy().to_string()).unwrap_or_else(|| "Archive".into())
            } else {
                s.picks[0].parent().and_then(|p| p.file_name()).map(|x| x.to_string_lossy().to_string()).unwrap_or_else(|| "Archive".into())
            };
            drop(s);
            ui.set_out_name(ss(name));
        }
        let was = self.st().mode;
        if was != Mode::Create {
            self.set_mode(Mode::Create, true);
        } else {
            self.play("copy");
        }
        self.refresh_picks();
    }

    fn remove_pick(&self, i: usize) {
        {
            let mut s = self.st();
            if i < s.picks.len() {
                s.picks.remove(i);
            }
        }
        self.play("delete");
        if self.st().picks.is_empty() {
            self.ui().set_out_name(ss(""));
            self.set_mode(Mode::Empty, true);
        }
        self.refresh_picks();
    }

    fn refresh_picks(&self) {
        let ui = self.ui();
        let s = self.st();
        let mut budget = 200_000u32;
        let mut total = 0u64;
        let rows: Vec<Pick> = s
            .picks
            .iter()
            .map(|p| {
                let is_dir = p.is_dir();
                let size = dir_size(p, &mut budget);
                total += size;
                let parent = p.parent().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
                Pick { name: ss(file_name(p)), detail: ss(format!("{} · {}", format_size(size), parent)), is_dir }
            })
            .collect();
        let n = rows.len();
        let out = s.out_dir.clone().unwrap_or_default();
        drop(s);
        ui.set_picks(ModelRc::new(VecModel::from(rows)));
        ui.set_picks_summary(ss(format!("{} {} · {}", n, if n == 1 { "item" } else { "items" }, format_size(total))));
        ui.set_out_dir_text(ss(format!("Saved in {}", out.display())));
    }

    fn choose_out(&self) {
        if let Some(p) = rfd::FileDialog::new().set_title("Save the archive in").pick_folder() {
            self.st().out_dir = Some(p);
            self.refresh_picks();
        }
    }

    fn create(&self) {
        let ui = self.ui();
        let (picks, dir, fmt, level, delete, cfg_pw) = {
            let s = self.st();
            (
                s.picks.clone(),
                s.out_dir.clone().unwrap_or_default(),
                s.fmt_override.unwrap_or_else(|| Format::from_label(&s.cfg.format)),
                Level::from_index(s.cfg.level),
                s.cfg.delete_after_create,
                ui.get_password().to_string(),
            )
        };
        if picks.is_empty() {
            return;
        }
        let name = ui.get_out_name().to_string();
        let name = name.trim().trim_matches(|c| matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')).to_string();
        let name = if name.is_empty() { "Archive".to_string() } else { name };
        let out = archive::unique_path(&dir.join(format!("{}.{}", name, fmt.ext())));
        if fmt == Format::WinRar && crate::winrar::find().is_none() {
            ui.set_ask_tool(ss("winrar"));
            self.play("unavailable");
            return;
        }
        let password = if fmt.supports_password() && !cfg_pw.is_empty() { Some(cfg_pw) } else { None };
        let out2 = out.clone();
        self.run_job("create", "Creating", &file_name(&out), move |ctl, prog| {
            let opts = CreateOpts { fmt, level, password };
            let s = archive::create(&picks, &out2, &opts, ctl, prog)?;
            let size = std::fs::metadata(&out2).map(|m| m.len()).unwrap_or(0);
            if delete {
                let _ = trash::delete_all(&picks);
            }
            Ok(JobOut { text: format!("{} files · {} → {}", s.files, format_size(s.bytes), format_size(size)), show: Some(out2) })
        });
    }

    // ------------------------------------------------------------------------------------------ data

    fn reset_settings(&self) {
        let (geo, ) = (self.st().cfg.window,);
        let mut d = Settings::default();
        d.window = geo;
        d.save();
        {
            let mut s = self.st();
            s.cfg = d;
            s.stamp = Settings::stamp();
        }
        self.cfg_to_ui();
        self.apply_look();
        self.toast("Settings reset");
        self.play("refresh");
    }

    fn export_settings(&self) {
        if let Some(p) = rfd::FileDialog::new().set_file_name("stellarzip-settings.json").add_filter("JSON", &["json"]).save_file() {
            let ok = serde_json::to_string_pretty(&self.st().cfg).ok().and_then(|s| std::fs::write(p, s).ok()).is_some();
            self.toast(if ok { "Settings exported" } else { "Could not export" });
            self.play(if ok { "success" } else { "error" });
        }
    }

    fn import_settings(&self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
            match std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<Settings>(&s).ok()) {
                Some(mut c) => {
                    c.window = self.st().cfg.window;
                    c.save();
                    {
                        let mut s = self.st();
                        s.cfg = c;
                        s.stamp = Settings::stamp();
                    }
                    self.cfg_to_ui();
                    self.apply_look();
                    self.toast("Settings imported");
                    self.play("success");
                }
                None => {
                    self.toast("That file has no StellarZIP settings");
                    self.play("error");
                }
            }
        }
    }
}

fn format_note(f: &str) -> &'static str {
    match f {
        "ZIP" => "Opens everywhere. A password uses AES-256.",
        "7Z" => "The smallest files. A password also hides the names.",
        "TAR.GZ" => "Fast, common on Linux and macOS. No password.",
        "TAR.XZ" => "Very small, but slower. No password.",
        "TAR.ZST" => "Very fast and small. No password.",
        "RAR" => "Made by your own WinRAR, an outside program: RAR is proprietary. A password hides the names.",
        _ => "No password.",
    }
}
