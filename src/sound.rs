//! Interface sounds: StellarHub's Orbital set (CC0), embedded in the program. One sound per gesture,
//! each with its own gain and minimum gap, grouped as in the other Stellar apps (interface, alerts, tasks, system).

use crate::settings::Settings;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Source};
use std::collections::HashMap;
use std::io::Cursor;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Ui,
    Alerts,
    Tasks,
    System,
}

static SOUNDS: &[(&str, &[u8], f32, u64, Group)] = &[
    ("click", include_bytes!("../assets/sounds/click.ogg"), 0.5, 40, Group::Ui),
    ("hover", include_bytes!("../assets/sounds/hover.ogg"), 0.165, 70, Group::Ui),
    ("hover_soft", include_bytes!("../assets/sounds/hover_soft.ogg"), 0.21, 90, Group::Ui),
    ("tab_switch", include_bytes!("../assets/sounds/tab_switch.ogg"), 0.45, 80, Group::Ui),
    ("navigate_click", include_bytes!("../assets/sounds/navigate_click.ogg"), 0.5, 120, Group::Ui),
    ("dropdown", include_bytes!("../assets/sounds/dropdown.ogg"), 0.45, 80, Group::Ui),
    ("palette_open", include_bytes!("../assets/sounds/palette_open.ogg"), 0.45, 150, Group::Ui),
    ("focus_move", include_bytes!("../assets/sounds/focus_move.ogg"), 0.2, 45, Group::Ui),
    ("panel_open", include_bytes!("../assets/sounds/panel_open.ogg"), 0.45, 150, Group::Ui),
    ("panel_close", include_bytes!("../assets/sounds/panel_close.ogg"), 0.4, 150, Group::Ui),
    ("toggle_on", include_bytes!("../assets/sounds/toggle_on.ogg"), 0.45, 60, Group::Ui),
    ("toggle_off", include_bytes!("../assets/sounds/toggle_off.ogg"), 0.34, 60, Group::Ui),
    ("key_type", include_bytes!("../assets/sounds/key_type.ogg"), 0.21, 30, Group::Ui),
    ("toast", include_bytes!("../assets/sounds/toast.ogg"), 0.47, 400, Group::Alerts),
    ("success", include_bytes!("../assets/sounds/success.ogg"), 0.5, 300, Group::Alerts),
    ("warning", include_bytes!("../assets/sounds/warning.ogg"), 0.5, 300, Group::Alerts),
    ("error", include_bytes!("../assets/sounds/error.ogg"), 0.45, 300, Group::Alerts),
    ("unavailable", include_bytes!("../assets/sounds/unavailable.ogg"), 0.45, 400, Group::Alerts),
    ("scan_start", include_bytes!("../assets/sounds/scan_start.ogg"), 0.5, 500, Group::Tasks),
    ("progress_tick", include_bytes!("../assets/sounds/progress_tick.ogg"), 0.25, 220, Group::Tasks),
    ("delete", include_bytes!("../assets/sounds/delete.ogg"), 0.5, 200, Group::Tasks),
    ("undo", include_bytes!("../assets/sounds/undo.ogg"), 0.5, 200, Group::Tasks),
    ("copy", include_bytes!("../assets/sounds/copy.ogg"), 0.45, 200, Group::Tasks),
    ("refresh", include_bytes!("../assets/sounds/refresh.ogg"), 0.45, 300, Group::Tasks),
    ("app_start", include_bytes!("../assets/sounds/app_start.ogg"), 0.5, 3000, Group::System),
    ("app_exit", include_bytes!("../assets/sounds/app_exit.ogg"), 0.5, 2000, Group::System),
    ("update_installed", include_bytes!("../assets/sounds/update_installed.ogg"), 0.55, 2000, Group::System),
    ("update_available", include_bytes!("../assets/sounds/update_available.ogg"), 0.5, 2000, Group::System),
    ("navigate_swoosh_1", include_bytes!("../assets/sounds/navigate_swoosh_1.ogg"), 0.53, 0, Group::Ui),
    ("navigate_swoosh_2", include_bytes!("../assets/sounds/navigate_swoosh_2.ogg"), 0.55, 0, Group::Ui),
    ("navigate_swoosh_3", include_bytes!("../assets/sounds/navigate_swoosh_3.ogg"), 0.58, 0, Group::Ui),
    ("navigate_swoosh_4", include_bytes!("../assets/sounds/navigate_swoosh_4.ogg"), 0.57, 0, Group::Ui),
    ("navigate_swoosh_5", include_bytes!("../assets/sounds/navigate_swoosh_5.ogg"), 0.59, 0, Group::Ui),
    ("navigate_swoosh_6", include_bytes!("../assets/sounds/navigate_swoosh_6.ogg"), 0.46, 0, Group::Ui),
    ("navigate_swoosh_7", include_bytes!("../assets/sounds/navigate_swoosh_7.ogg"), 0.54, 0, Group::Ui),
];

pub struct Sound {
    stream: Option<(OutputStream, OutputStreamHandle)>,
    tried: bool,
    last: HashMap<&'static str, Instant>,
    swoosh: usize,
}

impl Sound {
    pub fn new() -> Sound {
        Sound { stream: None, tried: false, last: HashMap::new(), swoosh: 0 }
    }

    fn handle(&mut self) -> Option<&OutputStreamHandle> {
        if !self.tried {
            self.tried = true;
            self.stream = OutputStream::try_default().ok();
        }
        self.stream.as_ref().map(|s| &s.1)
    }

    fn on(s: &Settings, g: Group) -> bool {
        s.sounds
            && s.volume > 0.0
            && match g {
                Group::Ui => s.sound_ui,
                Group::Alerts => s.sound_alerts,
                Group::Tasks => s.sound_tasks,
                Group::System => s.sound_system,
            }
    }

    /// Plays `name` if its group is on. `force` plays it whatever the groups say (the settings' sample button).
    pub fn play(&mut self, s: &Settings, name: &str, force: bool) {
        let Some(&(key, bytes, gain, gap, group)) = SOUNDS.iter().find(|x| x.0 == name) else { return };
        if !force && !Self::on(s, group) {
            return;
        }
        if s.volume <= 0.0 {
            return;
        }
        let now = Instant::now();
        if let Some(t) = self.last.get(key) {
            if now.duration_since(*t) < Duration::from_millis(gap) {
                return;
            }
        }
        self.last.insert(key, now);
        let vol = (s.volume * s.volume * 1.6).min(1.6) * gain;
        let Some(h) = self.handle() else { return };
        if let Ok(src) = Decoder::new(Cursor::new(bytes)) {
            let _ = h.play_raw(src.amplify(vol).convert_samples());
        }
    }

    /// A view change: the trackpad click and, a moment later, one of seven swooshes in turn.
    pub fn navigate(&mut self, s: &Settings) {
        self.play(s, "navigate_click", false);
        self.swoosh = (self.swoosh % 7) + 1;
        let n = format!("navigate_swoosh_{}", self.swoosh);
        self.play(s, &n, false);
    }
}
