//! NovOS Settings App — NovUI rebuild
//!
//! First app rebuilt using the full NovUI pipeline.
//! Implements the App trait. Never calls framebuffer directly.
//! All state owned by SettingsApp. Only mutated in on_event().
//! All text through NCL/ALE. (RFC-0005 compliant)
//!
//! Pipeline: App::build() → View → Layout → Renderer → Canvas → FB
//!
//! Sections:
//!   Appearance — Accent color picker
//!   Language   — ALE level selector (Beginner/Enthusiast/Professional)
//!   Sound      — System sounds toggle
//!   Garage     — Units, OBD-II preferences
//!   System     — About NovOS, version, heap status

use crate::novui::app::{App, AppEvent, AppId, AppRunner, EventResult, Version, WidgetId};
use crate::novui::view::View;
use crate::novui::state::AppState;
use crate::ndl::{self, AccentColor, color};
use crate::ncl::{self, ExperienceLevel};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use spin::Mutex;

// ── Widget IDs ────────────────────────────────────────────────────────────────
// Stable IDs — never change these once shipped (Rule 5: public API stable)

mod ids {
    // Sidebar navigation
    pub const NAV_APPEARANCE: u32 = 10;
    pub const NAV_LANGUAGE:   u32 = 11;
    pub const NAV_SOUND:      u32 = 12;
    pub const NAV_GARAGE:     u32 = 13;
    pub const NAV_SYSTEM:     u32 = 14;

    // Appearance — accent color buttons
    pub const ACCENT_BLUE:    u32 = 20;
    pub const ACCENT_RED:     u32 = 21;
    pub const ACCENT_YELLOW:  u32 = 22;
    pub const ACCENT_ORANGE:  u32 = 23;
    pub const ACCENT_GREEN:   u32 = 24;
    pub const ACCENT_WHITE:   u32 = 25;

    // Language — level cards
    pub const LEVEL_BEGINNER:     u32 = 30;
    pub const LEVEL_ENTHUSIAST:   u32 = 31;
    pub const LEVEL_PROFESSIONAL: u32 = 32;

    // Sound
    pub const TOGGLE_SOUND:    u32 = 40;
    pub const BTN_TEST_SOUND:  u32 = 41;

    // Garage
    pub const BTN_OBD_CONNECT: u32 = 50;

    // System (no interactive widgets — display only)
}

// ── Settings Sections ─────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
pub enum Section {
    Appearance,
    Language,
    Sound,
    Garage,
    System,
}

impl Section {
    fn label(self) -> &'static str {
        match self {
            Section::Appearance => "Appearance",
            Section::Language   => "Language",
            Section::Sound      => "Sound",
            Section::Garage     => "Garage",
            Section::System     => "System",
        }
    }
}

// ── App State ─────────────────────────────────────────────────────────────────

pub struct SettingsApp {
    section: Section,
}

impl SettingsApp {
    pub const fn new() -> Self {
        SettingsApp { section: Section::Appearance }
    }
}

// ── App Trait Implementation ──────────────────────────────────────────────────

impl App for SettingsApp {
    fn id(&self)      -> AppId  { AppId::new("nov.settings") }
    fn title(&self)   -> &str   { "Settings" }
    fn version(&self) -> Version { Version::V1_0_0 }
    fn window_size(&self) -> (u32, u32) { (680, 460) }
    fn min_window_size(&self) -> (u32, u32) { (480, 320) }

    // ── build() — pure, no side effects ──────────────────────────────────────

    fn build(&self) -> View {
        View::row()
            .spacing(0)
            .fill_w()
            .fill_h()
            // Sidebar — section navigation
            .child(self.build_sidebar())
            // Content — active section
            .child(self.build_content())
    }

    // ── on_event() — only place state mutates ────────────────────────────────

    fn on_event(&mut self, event: &AppEvent) -> EventResult {
        match event {
            AppEvent::Clicked(id) => self.handle_click(id.0),
            AppEvent::CloseRequested => {
                close();
                EventResult::Handled
            }
            _ => EventResult::Ignored,
        }
    }

    fn on_launch(&mut self) {
        crate::ndl::sound::window_open();
    }

    fn shutdown(&mut self) {
        crate::ndl::sound::window_close();
    }
}

impl SettingsApp {
    // ── Sidebar ───────────────────────────────────────────────────────────────

    fn build_sidebar(&self) -> View {
        let s = self.section;
        View::sidebar()
            .spacing(2)
            .child(View::section_header("SETTINGS"))
            .child(View::nav_item(
                &ncl::translate(Section::Appearance.label()),
                s == Section::Appearance, ids::NAV_APPEARANCE))
            .child(View::nav_item(
                &ncl::translate(Section::Language.label()),
                s == Section::Language, ids::NAV_LANGUAGE))
            .child(View::nav_item(
                &ncl::translate(Section::Sound.label()),
                s == Section::Sound, ids::NAV_SOUND))
            .child(View::nav_item(
                &ncl::translate(Section::Garage.label()),
                s == Section::Garage, ids::NAV_GARAGE))
            .child(View::nav_item(
                &ncl::translate(Section::System.label()),
                s == Section::System, ids::NAV_SYSTEM))
    }

    // ── Content area ──────────────────────────────────────────────────────────

    fn build_content(&self) -> View {
        match self.section {
            Section::Appearance => self.build_appearance(),
            Section::Language   => self.build_language(),
            Section::Sound      => self.build_sound(),
            Section::Garage     => self.build_garage(),
            Section::System     => self.build_system(),
        }
    }

    // ── Appearance ────────────────────────────────────────────────────────────

    fn build_appearance(&self) -> View {
        let current = *ndl::ACCENT.lock();

        let accents = [
            (AccentColor::Blue,   "Electric Blue",      ids::ACCENT_BLUE),
            (AccentColor::Red,    "Performance Red",    ids::ACCENT_RED),
            (AccentColor::Yellow, "AMG Yellow",         ids::ACCENT_YELLOW),
            (AccentColor::Orange, "McLaren Orange",     ids::ACCENT_ORANGE),
            (AccentColor::Green,  "British Racing Green", ids::ACCENT_GREEN),
            (AccentColor::White,  "Platinum White",     ids::ACCENT_WHITE),
        ];

        let mut accent_buttons: Vec<View> = accents.iter().map(|(a, name, id)| {
            let selected_label = if *a == current {
                format!("✓ {}", name)
            } else {
                alloc::string::String::from(*name)
            };
            // Use primary button style for selected, secondary for others
            if *a == current {
                View::button(&selected_label, *id).width(180)
            } else {
                View::button_secondary(&selected_label, *id).width(180)
            }
        }).collect();

        View::column()
            .padding(16)
            .spacing(12)
            .fill_w()
            .fill_h()
            .child(View::section_header("ACCENT COLOR"))
            .child(View::caption(
                "One accent color. Applied everywhere."))
            .child(View::column()
                .spacing(8)
                .children(accent_buttons))
            .child(View::separator())
            .child(View::section_header("PREVIEW"))
            .child(View::card(
                "NovOS",
                &format!("Premium computing. Automotive soul. — {}", current.name()),
                true,
            ))
    }

    // ── Language (ALE) ────────────────────────────────────────────────────────

    fn build_language(&self) -> View {
        let current = ncl::current_level();

        let levels = [
            (ExperienceLevel::Beginner,
             "Beginner",
             "Simple language. No abbreviations. Friendly explanations.",
             ids::LEVEL_BEGINNER),
            (ExperienceLevel::Enthusiast,
             "Enthusiast",
             "Standard automotive terminology. Proper names.",
             ids::LEVEL_ENTHUSIAST),
            (ExperienceLevel::Professional,
             "Professional",
             "Workshop shorthand. Full abbreviations. ECU, MAF, DTC.",
             ids::LEVEL_PROFESSIONAL),
        ];

        let level_cards: Vec<View> = levels.iter().map(|(level, name, desc, id)| {
            View::card(name, desc, *level == current)
                .with_id(*id)
                .fill_w()
        }).collect();

        View::column()
            .padding(16)
            .spacing(12)
            .fill_w()
            .fill_h()
            .child(View::section_header("AUTOMOTIVE LANGUAGE ENGINE"))
            .child(View::caption(
                "How NovOS communicates with you. Same features. Different language."))
            .child(View::column().spacing(8).children(level_cards))
            .child(View::separator())
            .child(View::section_header("LIVE PREVIEW"))
            .child(View::label("ECU:", ncl::term("ECU")))
            .child(View::label("DTC:", ncl::term("DTC")))
            .child(View::label("MIL:", ncl::term("MIL")))
            .child(View::label("Boost:", ncl::term("Boost")))
    }

    // ── Sound ─────────────────────────────────────────────────────────────────

    fn build_sound(&self) -> View {
        let sound_on = ndl::sound::enabled();

        View::column()
            .padding(16)
            .spacing(12)
            .fill_w()
            .fill_h()
            .child(View::section_header("SYSTEM SOUNDS"))
            .child(View::toggle("System Sounds", sound_on, ids::TOGGLE_SOUND))
            .child(View::separator())
            .child(View::section_header("ACOUSTIC IDENTITY"))
            .child(View::caption(
                "NovOS uses an automotive-inspired acoustic identity."))
            .child(View::caption(
                "Inspired by BMW startup · Mercedes confirmation · Audi ambience"))
            .child(View::separator())
            .child(View::status("Startup tone",      sound_on))
            .child(View::status("Window sounds",     sound_on))
            .child(View::status("Notification chime", sound_on))
            .child(View::status("Click feedback",    sound_on))
            .child(View::status("OBD-II tones",      sound_on))
            .child(View::separator())
            .child(View::button("Test Sound", ids::BTN_TEST_SOUND).width(120))
    }

    // ── Garage ────────────────────────────────────────────────────────────────

    fn build_garage(&self) -> View {
        let obd_connected = *crate::obd::OBD_STATE.lock()
            == crate::obd::ObdState::Connected;
        let virtual_mode = *crate::obd::VIRTUAL_MODE.lock();

        View::column()
            .padding(16)
            .spacing(12)
            .fill_w()
            .fill_h()
            .child(View::section_header("UNITS"))
            .child(View::label("Distance:", "Miles"))
            .child(View::label("Pressure:", "PSI"))
            .child(View::label("Temperature:", "Celsius"))
            .child(View::separator())
            .child(View::section_header("OBD-II"))
            .child(View::status(
                &format!("{} Adapter",  ncl::term("OBD")),
                obd_connected))
            .child(View::label(
                "Mode:",
                if virtual_mode { "Virtual (simulation)" } else { "Hardware (COM2)" }))
            .child(View::button(
                &format!("Connect {}", ncl::term("OBD")),
                ids::BTN_OBD_CONNECT).width(160))
    }

    // ── System ────────────────────────────────────────────────────────────────

    fn build_system(&self) -> View {
        let used_kb  = crate::ik::memory::heap_used() / 1024;
        let total_kb = crate::ik::memory::HEAP_SIZE / 1024;
        let pct      = (used_kb * 100 / total_kb.max(1)) as u32;

        View::column()
            .padding(16)
            .spacing(10)
            .fill_w()
            .fill_h()
            .child(View::heading("NovOS"))
            .child(View::caption("The home for your automotive life."))
            .child(View::separator())
            .child(View::label("Version:",      "NovOS 0.3 (pre-alpha)"))
            .child(View::label("Architecture:", "x86_64 bare-metal"))
            .child(View::label("Language:",     "Rust (nightly)"))
            .child(View::label("NDL:",          crate::ndl::principles::version()))
            .child(View::label("NovUI:",        "1.0.0"))
            .child(View::separator())
            .child(View::section_header("HEAP MEMORY"))
            .child(View::label("Used:", &format!("{}KB / {}KB ({}%)",
                used_kb, total_kb, pct)))
            .child(View::progress(pct, 80))
            .child(View::separator())
            .child(View::section_header("PROCESSES"))
            .child(View::label("Count:",
                &format!("{}", crate::ik::process::PROCESS_TABLE.lock()
                    .window_count_proxy())))
            .child(View::label("Scheduler:",
                &format!("ticks={}", crate::timer::ticks())))
    }

    // ── Event handler ─────────────────────────────────────────────────────────

    fn handle_click(&mut self, id: u32) -> EventResult {
        match id {
            // Section navigation
            ids::NAV_APPEARANCE => { self.section = Section::Appearance; EventResult::Rebuild }
            ids::NAV_LANGUAGE   => { self.section = Section::Language;   EventResult::Rebuild }
            ids::NAV_SOUND      => { self.section = Section::Sound;      EventResult::Rebuild }
            ids::NAV_GARAGE     => { self.section = Section::Garage;     EventResult::Rebuild }
            ids::NAV_SYSTEM     => { self.section = Section::System;     EventResult::Rebuild }

            // Accent color
            ids::ACCENT_BLUE    => { ndl::set_accent(AccentColor::Blue);   crate::ndl::sound::success(); EventResult::Rebuild }
            ids::ACCENT_RED     => { ndl::set_accent(AccentColor::Red);    crate::ndl::sound::success(); EventResult::Rebuild }
            ids::ACCENT_YELLOW  => { ndl::set_accent(AccentColor::Yellow); crate::ndl::sound::success(); EventResult::Rebuild }
            ids::ACCENT_ORANGE  => { ndl::set_accent(AccentColor::Orange); crate::ndl::sound::success(); EventResult::Rebuild }
            ids::ACCENT_GREEN   => { ndl::set_accent(AccentColor::Green);  crate::ndl::sound::success(); EventResult::Rebuild }
            ids::ACCENT_WHITE   => { ndl::set_accent(AccentColor::White);  crate::ndl::sound::success(); EventResult::Rebuild }

            // Language level
            ids::LEVEL_BEGINNER     => { ncl::apply_first_boot_selection(1); crate::ndl::sound::click(); EventResult::Rebuild }
            ids::LEVEL_ENTHUSIAST   => { ncl::apply_first_boot_selection(2); crate::ndl::sound::click(); EventResult::Rebuild }
            ids::LEVEL_PROFESSIONAL => { ncl::apply_first_boot_selection(3); crate::ndl::sound::click(); EventResult::Rebuild }

            // Sound toggle
            ids::TOGGLE_SOUND => {
                let current = crate::ndl::sound::enabled();
                crate::ndl::sound::set_enabled(!current);
                EventResult::Rebuild
            }
            ids::BTN_TEST_SOUND => {
                crate::ndl::sound::success();
                EventResult::Handled
            }

            // OBD connect
            ids::BTN_OBD_CONNECT => {
                match crate::obd::connect() {
                    Ok(_)  => crate::ndl::sound::obd_connect(),
                    Err(_) => crate::ndl::sound::error(),
                }
                EventResult::Rebuild
            }

            _ => EventResult::Ignored,
        }
    }
}

// ── Runtime state ─────────────────────────────────────────────────────────────

pub static APP: Mutex<SettingsApp>  = Mutex::new(SettingsApp::new());
pub static RUNNER: Mutex<Option<AppRunner>> = Mutex::new(None);

// ── Public API ────────────────────────────────────────────────────────────────

pub fn open() -> Result<crate::runtime::lifecycle::AppResult, crate::runtime::lifecycle::RuntimeError> {
    if RUNNER.lock().is_some() {
        // Already open — just focus
        if let Some(ref r) = *RUNNER.lock() {
            if let Some(id) = r.win_id { crate::wm::focus(id); }
        }
        return Ok(crate::runtime::lifecycle::AppResult::Background);
    }
    let mut runner = AppRunner::new(AppId::new("nov.settings"));
    runner.open_window("Settings", 680, 460);
    runner.mark_dirty();
    *RUNNER.lock() = Some(runner);
    APP.lock().on_launch();
    crate::ui::request_redraw();
    Ok(crate::runtime::lifecycle::AppResult::Background)
}

pub fn close() {
    APP.lock().shutdown();
    if let Some(ref mut r) = *RUNNER.lock() {
        r.close_window();
    }
    *RUNNER.lock() = None;
    crate::ui::request_redraw();
}

pub fn is_visible() -> bool { RUNNER.lock().is_some() }

pub fn draw() {
    let mut runner_lock = RUNNER.lock();
    if let Some(ref mut runner) = *runner_lock {
        runner.frame(&mut *APP.lock());
    }
}

pub fn handle_click(mx: u32, my: u32) {
    let win_id = {
        let lock = RUNNER.lock();
        lock.as_ref().and_then(|r| r.win_id)
    };
    let win_id = match win_id { Some(id) => id, None => return };

    let (cx, cy, cw, ch) = match crate::wm::get_content_area(win_id) {
        Some(c) => c, None => return,
    };
    if mx < cx || my < cy || mx > cx + cw || my > cy + ch { return; }

    // Route click through sidebar nav hit testing
    let sidebar_w = crate::ndl::component::SIDEBAR_W;
    let item_h    = crate::ndl::component::BTN_H + crate::ndl::spacing::XS;
    let header_h  = crate::ndl::typography::TypeRole::Body.line_height()
                    + crate::ndl::spacing::XS * 2;
    let first_y   = cy + header_h;

    let nav_ids = [
        ids::NAV_APPEARANCE,
        ids::NAV_LANGUAGE,
        ids::NAV_SOUND,
        ids::NAV_GARAGE,
        ids::NAV_SYSTEM,
    ];

    if mx >= cx && mx < cx + sidebar_w {
        for (i, &nav_id) in nav_ids.iter().enumerate() {
            let iy = first_y + i as u32 * item_h;
            if my >= iy && my < iy + item_h {
                let event = AppEvent::Clicked(WidgetId(nav_id));
                let mut runner_lock = RUNNER.lock();
                if let Some(ref mut runner) = *runner_lock {
                    runner.dispatch(&mut *APP.lock(), event);
                }
                crate::ui::request_redraw();
                return;
            }
        }
    }

    // Content area — accent/level/toggle buttons
    // Simple vertical scan of content area
    let content_x = cx + sidebar_w + 1;
    if mx >= content_x {
        let rel_y = my.saturating_sub(cy + header_h + crate::ndl::spacing::MD);
        let btn_h  = crate::ndl::component::BTN_H;
        let row    = rel_y / (btn_h + crate::ndl::spacing::SM);

        let section = APP.lock().section;
        let click_id = match section {
            Section::Appearance => match row {
                0 => Some(ids::ACCENT_BLUE),
                1 => Some(ids::ACCENT_RED),
                2 => Some(ids::ACCENT_YELLOW),
                3 => Some(ids::ACCENT_ORANGE),
                4 => Some(ids::ACCENT_GREEN),
                5 => Some(ids::ACCENT_WHITE),
                _ => None,
            },
            Section::Language => match row {
                0 | 1 => Some(ids::LEVEL_BEGINNER),
                2 | 3 => Some(ids::LEVEL_ENTHUSIAST),
                4 | 5 => Some(ids::LEVEL_PROFESSIONAL),
                _ => None,
            },
            Section::Sound => match row {
                0 => Some(ids::TOGGLE_SOUND),
                _ => None,
            },
            Section::Garage => match row {
                _ => Some(ids::BTN_OBD_CONNECT),
            },
            Section::System => None,
        };

        if let Some(id) = click_id {
            let event = AppEvent::Clicked(WidgetId(id));
            let mut runner_lock = RUNNER.lock();
            if let Some(ref mut runner) = *runner_lock {
                runner.dispatch(&mut *APP.lock(), event);
            }
            crate::ui::request_redraw();
        }
    }
}

pub fn handle_key(c: u8) {
    if c == 0x1B { close(); } // Escape
}

pub struct SettingsState {
    pub visible: bool,
    pub win_id:  Option<crate::wm::WinId>,
}

impl SettingsState {
    pub const fn new() -> Self {
        SettingsState { visible: false, win_id: None }
    }
    pub fn handle_key(&mut self, c: u8) {
        if c == 0x1B { close(); }
    }
}

pub static SETTINGS: Mutex<SettingsState> = Mutex::new(SettingsState::new());
