//! NovUI Sandbox — Developer Tool
//!
//! Every NovUI widget. Every state. One screen.
//! Use this every day when building NovUI widgets.
//!
//! Sections:
//!   Buttons      — primary, secondary, states
//!   Text         — all type roles
//!   Cards        — normal, selected
//!   Inputs       — text field, search, focused
//!   Toggles      — on/off
//!   Progress     — bars at 0%, 33%, 66%, 90%
//!   Status dots  — ok / error
//!   Labels       — key/value pairs
//!   Navigation   — sidebar items active/inactive
//!   Section headers
//!
//! This is NovUI's daily driver. Build it. Test in it. Fix it.

use crate::novui::app::{App, AppEvent, AppId, EventResult, Version, WidgetId};
use crate::novui::view::View;
use crate::novui::state::AppState;
use crate::ndl::{self, color};
use crate::platform::renderer::ClippedCanvas;
use spin::Mutex;

// ── Sandbox App ───────────────────────────────────────────────────────────────

pub struct SandboxApp {
    pub state: AppState,
    toggle_on: bool,
    progress:  u32,
    section:   usize,
}

impl SandboxApp {
    pub fn new() -> Self {
        SandboxApp {
            state:     AppState::new(),
            toggle_on: true,
            progress:  45,
            section:   0,
        }
    }
}

impl App for SandboxApp {
    fn id(&self)      -> AppId  { AppId::new("nov.sandbox") }
    fn title(&self)   -> &str   { "NovUI Sandbox" }
    fn version(&self) -> Version { Version::V1_0_0 }
    fn window_size(&self) -> (u32, u32) { (720, 480) }

    fn build(&self) -> View {
        let sections = ["Buttons", "Text", "Cards", "Inputs",
                        "Toggles", "Progress", "Status", "Labels"];

        View::row()
            .spacing(0)
            // Left: section nav
            .child(
                View::sidebar()
                    .spacing(2)
                    .child(View::section_header("WIDGETS"))
                    .children(
                        sections.iter().enumerate().map(|(i, name)| {
                            View::nav_item(name, i == self.section, (100 + i) as u32)
                        }).collect()
                    )
            )
            // Right: widget showcase
            .child(
                View::column()
                    .padding(16)
                    .spacing(12)
                    .fill_w()
                    .fill_h()
                    .child(self.build_section())
            )
    }

    fn on_event(&mut self, event: &AppEvent) -> EventResult {
        match event {
            AppEvent::Clicked(id) => {
                let idx = id.0;
                // Section nav: IDs 100–107
                if idx >= 100 && idx < 108 {
                    self.section = (idx - 100) as usize;
                    return EventResult::Rebuild;
                }
                // Toggle: ID 200
                if idx == 200 {
                    self.toggle_on = !self.toggle_on;
                    return EventResult::Rebuild;
                }
                // Progress up: ID 201, down: ID 202
                if idx == 201 { self.progress = (self.progress + 10).min(100); return EventResult::Rebuild; }
                if idx == 202 { self.progress = self.progress.saturating_sub(10); return EventResult::Rebuild; }
                EventResult::Handled
            }
            _ => EventResult::Ignored,
        }
    }
}

impl SandboxApp {
    fn build_section(&self) -> View {
        match self.section {
            0 => self.section_buttons(),
            1 => self.section_text(),
            2 => self.section_cards(),
            3 => self.section_inputs(),
            4 => self.section_toggles(),
            5 => self.section_progress(),
            6 => self.section_status(),
            7 => self.section_labels(),
            _ => View::text("Unknown section"),
        }
    }

    fn section_buttons(&self) -> View {
        View::column().spacing(12)
            .child(View::section_header("BUTTONS"))
            .child(View::row().spacing(8)
                .child(View::button("Primary",   1).width(130))
                .child(View::button_secondary("Secondary", 2).width(130))
            )
            .child(View::separator())
            .child(View::caption("States (visual only)"))
            .child(View::row().spacing(8)
                .child(View::button("Normal",   3).width(100))
                .child(View::button("Hovered",  4).width(100))
                .child(View::button("Pressed",  5).width(100))
                .child(View::button("Disabled", 6).width(100))
            )
    }

    fn section_text(&self) -> View {
        View::column().spacing(10)
            .child(View::section_header("TYPOGRAPHY"))
            .child(View::heading("Display L — Heading"))
            .child(View::text("Body — Standard content text. Readable at all sizes."))
            .child(View::caption("Caption — hints, metadata, secondary info"))
            .child(View::separator())
            .child(View::section_header("TYPE ROLES"))
            .child(View::label("DisplayXL",  "4× scale — splash screens"))
            .child(View::label("DisplayL",   "3× scale — major headings"))
            .child(View::label("Heading",    "2× scale — panel titles"))
            .child(View::label("Body",       "1× — standard text"))
            .child(View::label("Caption",    "1× dim — hints"))
            .child(View::label("Mono",       "1× — terminal, hex, values"))
    }

    fn section_cards(&self) -> View {
        View::column().spacing(8)
            .child(View::section_header("CARDS"))
            .child(View::card("Normal Card", "Not selected", false))
            .child(View::card("Selected Card", "With accent strip", true))
            .child(View::card("1999 Nissan Skyline GT-R R34", "Stage 2 Build | 450 HP", false))
            .child(View::card("1994 Toyota Supra MK4", "Stock | 320 HP", true))
    }

    fn section_inputs(&self) -> View {
        View::column().spacing(12)
            .child(View::section_header("INPUTS"))
            .child(View::input("Search files...", "", 300))
            .child(View::input("Search vehicles...", "Skyline", 301))
            .child(View::separator())
            .child(View::caption("Focused state — accent border + cursor"))
            .child(View::input("Type here...", "NovOS", 302))
    }

    fn section_toggles(&self) -> View {
        View::column().spacing(12)
            .child(View::section_header("TOGGLES"))
            .child(View::toggle("System Sounds",    self.toggle_on,  200))
            .child(View::toggle("Dark Mode",        true,            203))
            .child(View::toggle("Show Clock",       false,           204))
            .child(View::toggle("Disabled Toggle",  false,           205))
    }

    fn section_progress(&self) -> View {
        View::column().spacing(10)
            .child(View::section_header("PROGRESS BARS"))
            .child(View::label("Value:", &alloc::format!("{}%", self.progress)))
            .child(View::progress(self.progress, 80))
            .child(View::separator())
            .child(View::caption("Fixed values"))
            .child(View::progress(0,   0))
            .child(View::progress(33,  0))
            .child(View::progress(66,  0))
            .child(View::progress(90,  80))  // danger zone
            .child(View::progress(100, 80))  // full danger
            .child(View::separator())
            .child(View::row().spacing(8)
                .child(View::button("-10%", 202).width(80))
                .child(View::button("+10%", 201).width(80))
            )
    }

    fn section_status(&self) -> View {
        View::column().spacing(10)
            .child(View::section_header("STATUS INDICATORS"))
            .child(View::status("System OK",         true))
            .child(View::status("Network Online",    true))
            .child(View::status("OBD-II Connected",  false))
            .child(View::status("ATA Disk",          true))
            .child(View::status("SoundBlaster 16",   false))
            .child(View::separator())
            .child(View::section_header("ACCENT COLORS"))
            .child(View::label("Current Accent:", crate::ndl::ACCENT.lock().name()))
    }

    fn section_labels(&self) -> View {
        View::column().spacing(8)
            .child(View::section_header("LABEL PAIRS"))
            .child(View::label("NDL Version:",   crate::ndl::principles::version()))
            .child(View::label("NovUI Version:", "1.0.0"))
            .child(View::label("OS Version:",    "NovOS 0.3"))
            .child(View::label("Architecture:",  "x86_64 bare-metal"))
            .child(View::label("Heap:",          &alloc::format!("{}KB used",
                crate::ik::memory::heap_used() / 1024)))
            .child(View::separator())
            .child(View::section_header("SECTION HEADER (this one)"))
            .child(View::caption("Divider below"))
            .child(View::separator())
    }
}

// ── App state + open/close ────────────────────────────────────────────────────

pub static APP: Mutex<SandboxApp>  = Mutex::new(SandboxApp {
    state:     AppState::new_const(),
    toggle_on: true,
    progress:  45,
    section:   0,
});

pub static RUNNER: Mutex<Option<crate::novui::app::AppRunner>> = Mutex::new(None);

pub fn open() -> Result<crate::runtime::lifecycle::AppResult, crate::runtime::lifecycle::RuntimeError> {
    let mut runner = crate::novui::app::AppRunner::new(AppId::new("nov.sandbox"));
    runner.open_window("NovUI Sandbox", 720, 480);
    runner.mark_dirty();
    *RUNNER.lock() = Some(runner);
    crate::ui::request_redraw();
    Ok(crate::runtime::lifecycle::AppResult::Background)
}

pub fn close() {
    if let Some(ref mut r) = *RUNNER.lock() {
        r.close_window();
    }
    *RUNNER.lock() = None;
    crate::ui::request_redraw();
}

pub fn is_open() -> bool {
    RUNNER.lock().is_some()
}

pub fn draw() {
    let mut runner_lock = RUNNER.lock();
    if let Some(ref mut runner) = *runner_lock {
        let mut app = APP.lock();
        runner.frame(&mut *app);
    }
}

pub fn handle_click(mx: u32, my: u32) {
    // Hit test against the sandbox window content area
    let win_id = {
        let lock = RUNNER.lock();
        lock.as_ref().and_then(|r| r.win_id)
    };
    let win_id = match win_id { Some(id) => id, None => return };
    let (cx, cy, cw, ch) = match crate::wm::get_content_area(win_id) {
        Some(c) => c, None => return,
    };
    if mx < cx || my < cy || mx > cx + cw || my > cy + ch { return; }

    // Simple hit test — sidebar nav items
    let sidebar_w = crate::ndl::component::SIDEBAR_W;
    let item_h    = crate::ndl::component::BTN_H + crate::ndl::spacing::XS;
    let first_y   = cy + crate::ndl::typography::TypeRole::Body.line_height()
                      + crate::ndl::spacing::XS * 2;

    if mx >= cx && mx < cx + sidebar_w {
        for i in 0..8 {
            let iy = first_y + i as u32 * item_h;
            if my >= iy && my < iy + item_h {
                let event = AppEvent::Clicked(WidgetId(100 + i as u32));
                let mut runner_lock = RUNNER.lock();
                if let Some(ref mut runner) = *runner_lock {
                    let mut app = APP.lock();
                    runner.dispatch(&mut *app, event);
                }
                crate::ui::request_redraw();
                return;
            }
        }
    }

    // Button clicks in content area (simplified)
    let mut runner_lock = RUNNER.lock();
    if let Some(ref mut runner) = *runner_lock {
        let mut app = APP.lock();
        runner.dispatch(&mut *app, AppEvent::MousePressed {
            x: mx, y: my, button: crate::novui::app::MouseButton::Left,
        });
    }
}
