use crate::{animation::{Action, Motion}, config::{Config, snap_percent}, game_cursor::{GameCursorMode, ParkPose}, net, render::{Renderer, W, H}, ui_packs::UiPacks};
use slint::{ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel, Weak};
use std::{cell::Cell, ffi::c_void, ptr::null, sync::mpsc, thread, time::Instant};

slint::include_modules!();

pub(crate) enum Command {
    Apply(Config),
    Language(String),
    Preview(Action),
    Quit,
}

#[derive(Clone)]
pub(crate) struct UiBridge(Weak<SettingsWindow>);

impl UiBridge {
    pub fn open(&self, config: Config) {
        let _ = self.0.upgrade_in_event_loop(move |ui| {
            if !ui.get_opened() {
                if ui.get_pet_images().row_count() == 0 {
                    ui.set_pet_images(ModelRc::new(VecModel::from(pet_images())));
                }
                localize(&ui, &config.language);
                populate(&ui, &config);
                ui.set_save_state(0);
                if !ui.get_feedback_sending() {
                    ui.set_feedback_open(false);
                }
                ui.set_opened(true);
                check_version(&ui);
            }
            if ui.show().is_err() {
                ui.set_opened(false);
            }
        });
    }
    pub fn status(&self, success: bool) {
        let _ = self.0.upgrade_in_event_loop(move |ui| ui.set_save_state(if success { 1 } else { 2 }));
    }
}

fn strings<'a>(items: impl IntoIterator<Item = &'a str>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(items.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

fn language(ui: &SettingsWindow) -> &'static str {
    UiPacks::LANGUAGES.get(ui.get_language_index() as usize).map(|p| p.0).unwrap_or("en")
}

fn localize(ui: &SettingsWindow, code: &str) {
    let t = UiPacks::text(code);
    ui.set_language_index(UiPacks::index(code) as i32);
    ui.set_labels(Labels {
        settings: t.settings.into(),
        current: t.current.into(),
        latest: t.latest.into(),
        checking: t.checking.into(),
        unavailable: t.unavailable.into(),
        github: t.github.into(),
        feedback: t.feedback.into(),
        bad: t.bad.into(),
        good: t.good.into(),
        bad_hint: t.bad_hint.into(),
        good_hint: t.good_hint.into(),
        email: t.email.into(),
        message: t.message.into(),
        send: t.send.into(),
        sending: t.sending.into(),
        sent: t.sent.into(),
        failed: t.failed.into(),
        empty_email: t.empty_email.into(),
        empty_message: t.empty_message.into(),
        privacy: t.privacy.into(),
        language: t.language.into(),
        pets_heading: t.pets_heading.into(),
        pet_hint: t.pet_hint.into(),
        appearance: t.appearance.into(),
        size: t.size.into(),
        volume: t.volume.into(),
        follow: t.follow.into(),
        quality: t.quality.into(),
        drag: t.drag.into(),
        shake: t.shake.into(),
        roll: t.roll.into(),
        idle: t.idle.into(),
        click: t.click.into(),
        physical: t.physical.into(),
        game_cursor: t.game_cursor.into(),
        game_hint: t.game_hint.into(),
        game_delay: t.game_delay.into(),
        park_size: t.park_size.into(),
        park_pose: t.park_pose.into(),
        busy: t.busy.into(),
        action: t.action.into(),
        preview: t.preview.into(),
        apply: t.apply.into(),
        defaults: t.defaults.into(),
        close: t.close.into(),
        saved: t.saved.into(),
        save_failed: t.save_failed.into(),
        invalid_range: t.invalid_range.into(),
        select_pet: t.select_pet.into(),
        reset: t.reset.into(),
        pause: t.pause.into(),
        resume: t.resume.into(),
        exit: t.exit.into(),
    });
    ui.set_pet_names(strings(t.pet_names));
    let action = ui.get_action_index();
    let quality = ui.get_quality_index();
    let game_mode = ui.get_game_mode_index();
    let game_delay=ui.get_game_delay_index();
    let park_size=ui.get_park_size_index();
    let park_pose=ui.get_park_pose_index();
    ui.set_action_names(strings(t.actions));
    ui.set_quality_names(strings(t.qualities));
    ui.set_game_modes(strings(t.game_modes));
    ui.set_game_mode_index(game_mode.clamp(0, 5));
    ui.set_game_delays(strings(t.game_delays));
    ui.set_game_delay_index(game_delay.clamp(0, 2));
    ui.set_park_sizes(strings(t.park_sizes));
    ui.set_park_poses(strings(t.park_poses));
    ui.set_park_size_index(park_size.clamp(0, 1));
    ui.set_park_pose_index(park_pose.clamp(0, 3));
    ui.set_action_index(action.clamp(0, 15));
    ui.set_quality_index(quality.clamp(0, 3));
}

fn populate(ui: &SettingsWindow, c: &Config) {
    ui.set_selected_pet(c.coat.min(15) as i32);
    ui.set_scale(c.scale as f32);
    ui.set_volume(c.volume as f32);
    ui.set_follow(c.follow as f32);
    ui.set_quality_index(match c.quality { 2 => 0, 3 => 1, 4 => 2, _ => 3 });
    ui.set_yarn(c.yarn);
    ui.set_shake(c.shake);
    ui.set_roll(c.roll);
    ui.set_idle(c.idle);
    ui.set_click(c.click);
    ui.set_strict_mouse(c.strict_mouse);
    ui.set_game_mode_index(c.game_cursor_mode as i32);
    ui.set_game_delay_index(c.game_cursor_delay.clamp(1,3) as i32-1);
    ui.set_park_size_index(c.park_compact as i32);
    ui.set_park_pose_index(c.park_pose as i32);
    ui.set_busy(c.busy);
}

fn read_config(ui: &SettingsWindow) -> Config {
    Config {
        language: language(ui).into(),
        coat: ui.get_selected_pet().clamp(0, 15) as usize,
        scale: snap_percent(ui.get_scale().round().clamp(50., 200.) as u32, 50, 200),
        volume: snap_percent(ui.get_volume().round().clamp(0., 100.) as u32, 0, 100),
        follow: snap_percent(ui.get_follow().round().clamp(25., 200.) as u32, 25, 200),
        quality: [2, 3, 4, 6][ui.get_quality_index().clamp(0, 3) as usize],
        yarn: ui.get_yarn(),
        shake: ui.get_shake(),
        roll: ui.get_roll(),
        idle: ui.get_idle(),
        click: ui.get_click(),
        strict_mouse: ui.get_strict_mouse(),
        game_cursor_mode: GameCursorMode::from_number(ui.get_game_mode_index().clamp(0, 5) as u32),
        game_cursor_delay: ui.get_game_delay_index().clamp(0,2) as u32+1,
        park_compact: ui.get_park_size_index()==1,
        park_pose: ParkPose::from_number(ui.get_park_pose_index().clamp(0, 3) as u32),
        busy: ui.get_busy(),
        custom: false,
    }
}

// Only one cached image per animal: both thumbnail and large preview scale it.
fn pet_images() -> Vec<Image> {
    let sw = W * 2;
    let sh = H * 2;
    let mut renderer = Renderer::new(sw, sh);
    (0..16).map(|id| {
        let pixels = renderer.draw(Motion { time: 0.7, yaw: 0.74, look: 0.74, extra_scale: 1., ..Motion::default() }, id);
        let mut bounds = (sw, sh, 0usize, 0usize);
        for (i, p) in pixels.iter().enumerate() {
            if p >> 24 > 0 {
                let (x, y) = (i % sw, i / sw);
                bounds = (bounds.0.min(x), bounds.1.min(y), bounds.2.max(x + 1), bounds.3.max(y + 1));
            }
        }
        let (x0, y0, x1, y1) = bounds;
        if x1 <= x0 || y1 <= y0 { return Image::default(); }
        let width = x1 - x0;
        let height = y1 - y0;
        let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(width as u32, height as u32);
        for (i, out) in buffer.make_mut_slice().iter_mut().enumerate() {
            let p = pixels[(y0 + i / width) * sw + x0 + i % width];
            *out = Rgba8Pixel { r: (p >> 16) as u8, g: (p >> 8) as u8, b: p as u8, a: (p >> 24) as u8 };
        }
        Image::from_rgba8_premultiplied(buffer)
    }).collect()
}

thread_local! { static LAST_CHECK: Cell<Option<Instant>> = const { Cell::new(None) }; }
fn check_version(ui: &SettingsWindow) {
    if !LAST_CHECK.with(|last| {
        if last.get().is_some_and(|v| v.elapsed().as_secs() < 1800) { false }
        else { last.set(Some(Instant::now())); true }
    }) { return; }
    ui.set_version_state(0);
    let weak = ui.as_weak();
    thread::spawn(move || {
        let result = net::latest();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            match result {
                Ok(v) => { ui.set_latest_version(v.into()); ui.set_version_state(1); }
                Err(_) => ui.set_version_state(2),
            }
        });
    });
}

fn send_feedback(ui: &SettingsWindow) {
    if ui.get_feedback_sending() || !ui.get_feedback_open() { return; }
    let message = ui.get_feedback_message().to_string();
    let email = ui.get_feedback_email().trim().to_owned();
    if message.trim().is_empty() || message.chars().count() > 4000 {
        ui.set_feedback_state(4); return;
    }
    if !net::valid_email(&email) { ui.set_feedback_state(5); return; }
    let mood = match ui.get_mood() { 1 => "bad", 2 => "good", _ => return };
    let code = language(ui).to_owned();
    ui.set_feedback_sending(true);
    ui.set_feedback_state(1);
    let weak = ui.as_weak();
    thread::spawn(move || {
        let result = net::feedback(message, email, mood, code);
        let _ = weak.upgrade_in_event_loop(move |ui| {
            ui.set_feedback_sending(false);
            if result.is_ok() {
                ui.set_feedback_message("".into());
                ui.set_feedback_email("".into());
                ui.set_feedback_state(2);
            } else { ui.set_feedback_state(3); }
        });
    });
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(w: *mut c_void, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> *mut c_void;
}
fn open_project() {
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<_>>();
    unsafe { ShellExecuteW(std::ptr::null_mut(), wide("open").as_ptr(), wide(net::PROJECT).as_ptr(), null(), null(), 1); }
}

fn close(ui: &SettingsWindow) {
    ui.set_opened(false);
    if !ui.get_feedback_sending() { ui.set_feedback_open(false); }
}

pub fn run() {
    // Winit owns the main thread. All HWNDs used by the native pet stay on its worker.
    crate::win::init_dpi();
    let ui = match SettingsWindow::new() {
        Ok(ui) => ui,
        Err(e) => { crate::win::startup_error(&format!("Unable to initialize settings: {e}")); return; }
    };
    let (tx, rx) = mpsc::channel();
    ui.set_current_version(net::VERSION.into());
    ui.set_languages(strings(UiPacks::LANGUAGES.iter().map(|p| p.1)));
    let current = Config::load();
    localize(&ui, &current.language);
    populate(&ui, &current);
    {
        let weak = ui.as_weak();
        let tx = tx.clone();
        ui.on_apply(move || { if let Some(ui) = weak.upgrade() { let _ = tx.send(Command::Apply(read_config(&ui))); } });
    }
    {
        let weak = ui.as_weak();
        let tx = tx.clone();
        ui.on_language_changed(move |i| {
            if let (Some(ui), Some((code, _))) = (weak.upgrade(), UiPacks::LANGUAGES.get(i as usize)) {
                localize(&ui, code);
                let _ = tx.send(Command::Language((*code).into()));
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_reset(move || { if let Some(ui) = weak.upgrade() {
            populate(&ui, &Config { language: language(&ui).into(), ..Config::default() });
            ui.set_save_state(3);
        } });
    }
    {
        let tx = tx.clone();
        let weak = ui.as_weak();
        ui.on_preview(move || { if let Some(ui) = weak.upgrade() {
            if let Some(action) = Action::ALL.get(ui.get_action_index() as usize) {
                let _ = tx.send(Command::Preview(*action));
            }
        } });
    }
    {
        let weak = ui.as_weak();
        ui.on_send_feedback(move || { if let Some(ui) = weak.upgrade() { send_feedback(&ui); } });
    }
    ui.on_open_project(open_project);
    {
        let weak = ui.as_weak();
        ui.on_close_settings(move || { if let Some(ui) = weak.upgrade() { close(&ui); let _ = ui.hide(); } });
    }
    {
        let weak = ui.as_weak();
        ui.window().on_close_requested(move || {
            if let Some(ui) = weak.upgrade() { close(&ui); }
            slint::CloseRequestResponse::HideWindow
        });
    }
    let bridge = UiBridge(ui.as_weak());
    let worker = thread::spawn(move || {
        crate::win::run(bridge, rx);
        let _ = slint::invoke_from_event_loop(|| { let _ = slint::quit_event_loop(); });
    });
    if let Err(e) = slint::run_event_loop_until_quit() {
        crate::win::startup_error(&format!("Settings event loop failed: {e}"));
    }
    let _ = tx.send(Command::Quit);
    let _ = worker.join();
}
