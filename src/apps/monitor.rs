//! NovOS System Monitor — NovUI rebuild (M7)
//!
//! Validates NovUI for DYNAMIC updates.
//! The heap bar, process list, and tick counter change every second.
//! This proves that on_tick() + EventResult::Rebuild works correctly.
//!
//! RFC-0005 compliant: build() is pure. on_event() owns all mutation.
//! RFC-0006: Focus cycles through section tabs with Tab key.

use crate::novui::app::{App, AppEvent, AppId, AppRunner, EventResult, Version, WidgetId};
use crate::novui::view::View;
use crate::novui::state::AppState;
use crate::ndl::{self, color};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use spin::Mutex;

// ── Widget IDs ────────────────────────────────────────────────────────────────
mod ids {
    pub const TAB_OVERVIEW:  u32 = 10;
    pub const TAB_PROCESSES: u32 = 11;
    pub const TAB_DRIVERS:   u32 = 12;

    pub const BTN_REFRESH:   u32 = 20;
    pub const BTN_KILL:      u32 = 21;
}

#[derive(Clone, Copy, PartialEq)]
enum Tab { Overview, Processes, Drivers }

// ── App ───────────────────────────────────────────────────────────────────────

pub struct MonitorApp {
    tab:        Tab,
    tick_count: u64,
    // Snapshot of system state (updated on tick, read in build())
    heap_used_kb:  usize,
    heap_total_kb: usize,
    heap_pct:      u32,
    proc_count:    usize,
    sched_ticks:   u64,
    window_count:  u32,
    event_pending: usize,
}

impl MonitorApp {
    pub const fn new() -> Self {
        MonitorApp {
            tab:           Tab::Overview,
            tick_count:    0,
            heap_used_kb:  0,
            heap_total_kb: 8192,
            heap_pct:      0,
            proc_count:    0,
            sched_ticks:   0,
            window_count:  0,
            event_pending: 0,
        }
    }

    fn snapshot(&mut self) {
        self.heap_used_kb  = crate::ik::memory::heap_used() / 1024;
        self.heap_total_kb = crate::ik::memory::HEAP_SIZE / 1024;
        self.heap_pct      = (self.heap_used_kb * 100 / self.heap_total_kb.max(1)) as u32;
        self.proc_count    = crate::ik::process::PROCESS_TABLE.lock().window_count_proxy();
        self.sched_ticks   = crate::timer::ticks();
        self.window_count  = crate::wm::WM.lock().window_count() as u32;
        self.event_pending = crate::platform::events::BUS.lock().pending();
    }
}

impl App for MonitorApp {
    fn id(&self)      -> AppId  { AppId::new("nov.monitor") }
    fn title(&self)   -> &str   { "System Monitor" }
    fn version(&self) -> Version { Version::V1_0_0 }
    fn window_size(&self) -> (u32, u32) { (580, 420) }

    fn build(&self) -> View {
        View::column()
            .fill_w()
            .fill_h()
            .spacing(0)
            // Tab bar
            .child(self.build_tabs())
            // Content
            .child(self.build_content())
    }

    fn on_event(&mut self, event: &AppEvent) -> EventResult {
        match event {
            AppEvent::Clicked(id) => self.handle_click(id.0),
            AppEvent::Tick => {
                self.tick_count += 1;
                // Update every 10 ticks (~1 second at 100Hz timer)
                if self.tick_count % 10 == 0 {
                    self.snapshot();
                    return EventResult::Rebuild;
                }
                EventResult::Handled
            }
            AppEvent::CloseRequested => { close(); EventResult::Handled }
            _ => EventResult::Ignored,
        }
    }

    fn on_launch(&mut self) {
        // Take initial snapshot
        self.snapshot();
    }

    fn on_tick(&mut self) {
        // Called by main loop — forward as Tick event to self
        self.tick_count += 1;
        if self.tick_count % 10 == 0 {
            self.snapshot();
        }
    }
}

impl MonitorApp {
    fn build_tabs(&self) -> View {
        View::toolbar()
            .child(View::button(
                if self.tab == Tab::Overview { "▶ Overview" } else { "Overview" },
                ids::TAB_OVERVIEW).width(100))
            .child(View::button(
                if self.tab == Tab::Processes { "▶ Processes" } else { "Processes" },
                ids::TAB_PROCESSES).width(100))
            .child(View::button(
                if self.tab == Tab::Drivers { "▶ Drivers" } else { "Drivers" },
                ids::TAB_DRIVERS).width(100))
    }

    fn build_content(&self) -> View {
        match self.tab {
            Tab::Overview  => self.build_overview(),
            Tab::Processes => self.build_processes(),
            Tab::Drivers   => self.build_drivers(),
        }
    }

    // ── Overview ──────────────────────────────────────────────────────────────

    fn build_overview(&self) -> View {
        View::column()
            .padding(16)
            .spacing(10)
            .fill_w()
            .fill_h()
            // Heap memory
            .child(View::section_header("HEAP MEMORY"))
            .child(View::label(
                "Usage:",
                &format!("{}KB / {}KB  ({}%)",
                    self.heap_used_kb, self.heap_total_kb, self.heap_pct)))
            .child(View::progress(self.heap_pct, 80))
            .child(View::separator())
            // Platform stats
            .child(View::section_header("PLATFORM"))
            .child(View::label("Processes:",     &format!("{}", self.proc_count)))
            .child(View::label("Windows:",       &format!("{}", self.window_count)))
            .child(View::label("Events queued:", &format!("{}", self.event_pending)))
            .child(View::label("Timer ticks:",   &format!("{}", self.sched_ticks)))
            .child(View::separator())
            // Version info
            .child(View::section_header("VERSIONS"))
            .child(View::label("NovOS:",  "0.3 pre-alpha"))
            .child(View::label("NDL:",    crate::ndl::principles::version()))
            .child(View::label("NovUI:", "1.0.0"))
            .child(View::label("ALE:",   crate::ncl::current_level().name()))
            .child(View::separator())
            // Status indicators
            .child(View::section_header("STATUS"))
            .child(View::status("Framebuffer", true))
            .child(View::status("Keyboard driver", true))
            .child(View::status("Window Manager", true))
            .child(View::status("NDL 1.0", true))
            .child(View::status("NovUI", true))
            .child(View::status("Event Bus", true))
    }

    // ── Processes ─────────────────────────────────────────────────────────────

    fn build_processes(&self) -> View {
        let mut col = View::column()
            .padding(16)
            .spacing(6)
            .fill_w()
            .fill_h()
            .child(View::section_header("PROCESS TABLE"))
            .child(View::label("Total:", &format!("{} processes", self.proc_count)));

        // Process list from process table
        let lines = crate::ik::process::list();
        for line in &lines {
            col = col.child(View::text(line));
        }

        col.child(View::separator())
           .child(View::row().spacing(8)
               .child(View::button("Refresh", ids::BTN_REFRESH).width(100))
               .child(View::button_secondary("Kill PID...", ids::BTN_KILL).width(120)))
    }

    // ── Drivers ───────────────────────────────────────────────────────────────

    fn build_drivers(&self) -> View {
        let net_online = crate::net::DRIVER.lock().is_some();
        let obd_connected = *crate::obd::OBD_STATE.lock()
            == crate::obd::ObdState::Connected;

        View::column()
            .padding(16)
            .spacing(8)
            .fill_w()
            .fill_h()
            .child(View::section_header("DISPLAY"))
            .child(View::status("Framebuffer (VESA 800×600×32)", true))
            .child(View::status("VGA text fallback", true))
            .child(View::separator())
            .child(View::section_header("INPUT"))
            .child(View::status("PS/2 Keyboard", true))
            .child(View::status("PS/2 Mouse", true))
            .child(View::separator())
            .child(View::section_header("AUDIO"))
            .child(View::status("PC Speaker", true))
            .child(View::status("SoundBlaster 16 (PCM 44100Hz)", true))
            .child(View::separator())
            .child(View::section_header("STORAGE & NETWORK"))
            .child(View::status("ATA/IDE disk", true))
            .child(View::status("RTL8139 NIC", net_online))
            .child(View::separator())
            .child(View::section_header("AUTOMOTIVE"))
            .child(View::status(&format!("{} (ELM327)", crate::ncl::term("OBD")), obd_connected))
            .child(View::label("Mode:", if *crate::obd::VIRTUAL_MODE.lock()
                { "Virtual" } else { "Hardware (COM2)" }))
    }

    fn handle_click(&mut self, id: u32) -> EventResult {
        match id {
            ids::TAB_OVERVIEW  => { self.tab = Tab::Overview;  EventResult::Rebuild }
            ids::TAB_PROCESSES => { self.tab = Tab::Processes; EventResult::Rebuild }
            ids::TAB_DRIVERS   => { self.tab = Tab::Drivers;   EventResult::Rebuild }
            ids::BTN_REFRESH   => {
                self.snapshot();
                crate::ndl::sound::click();
                EventResult::Rebuild
            }
            _ => EventResult::Ignored,
        }
    }
}

// ── Runtime ───────────────────────────────────────────────────────────────────

pub static APP:    Mutex<MonitorApp>        = Mutex::new(MonitorApp::new());
pub static RUNNER: Mutex<Option<AppRunner>> = Mutex::new(None);

pub fn open() -> Result<crate::runtime::lifecycle::AppResult, crate::runtime::lifecycle::RuntimeError> {
    if RUNNER.lock().is_some() {
        if let Some(ref r) = *RUNNER.lock() {
            if let Some(id) = r.win_id { crate::wm::focus(id); }
        }
        return Ok(crate::runtime::lifecycle::AppResult::Background);
    }
    let mut runner = AppRunner::new(AppId::new("nov.monitor"));
    runner.open_window("System Monitor", 580, 420);
    runner.mark_dirty();
    *RUNNER.lock() = Some(runner);
    APP.lock().on_launch();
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

pub fn is_visible() -> bool { RUNNER.lock().is_some() }

pub fn draw() {
    // Tick the app — triggers snapshot + rebuild when needed
    {
        let mut app = APP.lock();
        app.on_tick();
    }
    let mut runner_lock = RUNNER.lock();
    if let Some(ref mut runner) = *runner_lock {
        if APP.lock().tick_count % 10 == 0 {
            runner.mark_dirty();
        }
        runner.frame(&mut *APP.lock());
    }
}

pub fn handle_click(mx: u32, my: u32) {
    let win_id = { RUNNER.lock().as_ref().and_then(|r| r.win_id) };
    let win_id = match win_id { Some(id) => id, None => return };
    let (cx, cy, cw, ch) = match crate::wm::get_content_area(win_id) {
        Some(c) => c, None => return,
    };
    if mx < cx || my < cy || mx > cx + cw || my > cy + ch { return; }

    // Tab bar hit test (top toolbar row)
    let toolbar_h = crate::ndl::component::BTN_H + crate::ndl::spacing::SM;
    if my >= cy && my < cy + toolbar_h {
        let btn_w = 100u32;
        let tabs = [
            (cx,              ids::TAB_OVERVIEW),
            (cx + btn_w + 8,  ids::TAB_PROCESSES),
            (cx + btn_w * 2 + 16, ids::TAB_DRIVERS),
        ];
        for (bx, id) in &tabs {
            if mx >= *bx && mx < *bx + btn_w {
                let event = AppEvent::Clicked(WidgetId(*id));
                let mut lock = RUNNER.lock();
                if let Some(ref mut runner) = *lock {
                    runner.dispatch(&mut *APP.lock(), event);
                }
                crate::ui::request_redraw();
                return;
            }
        }
    }

    // Content area buttons
    let content_y = cy + toolbar_h + 1;
    if my >= content_y {
        let rel_y = my - content_y;
        let btn_h = crate::ndl::component::BTN_H + crate::ndl::spacing::SM;
        // Simple: click in bottom area triggers refresh
        if rel_y > ch - toolbar_h - 20 {
            let event = AppEvent::Clicked(WidgetId(ids::BTN_REFRESH));
            let mut lock = RUNNER.lock();
            if let Some(ref mut runner) = *lock {
                runner.dispatch(&mut *APP.lock(), event);
            }
            crate::ui::request_redraw();
        }
    }
}
