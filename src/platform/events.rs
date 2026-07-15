//! NovOS Event Bus
//!
//! System-wide publish/subscribe event system.
//! Apps and services communicate through events — never directly.
//!
//! This makes NovOS modular. Any component can react to any event
//! without knowing who published it.
//!
//! Example flow:
//!   OBD connects
//!     → publishes OBD::Connected event
//!     → Garage app updates status
//!     → Status bar updates
//!     → NOV AI becomes aware
//!     → Notification appears
//!
//! Events are queued and processed in the main loop.
//! No callbacks — pull model to avoid re-entrancy issues in no_std.

use alloc::vec::Vec;
use spin::Mutex;

// ── Event Types ───────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EventKind {
    // System lifecycle
    SystemBoot,
    SystemShutdown,
    SystemSleep,
    SystemWake,

    // App lifecycle
    AppLaunched,      // data: app index
    AppClosed,        // data: app index
    AppCrashed,       // data: app index
    AppFocused,       // data: app index

    // Window Manager
    WindowOpened,
    WindowClosed,
    WindowMinimized,
    WindowMaximized,
    WindowFocused,
    WindowMoved,
    WindowResized,

    // OBD / Automotive
    OBDConnected,
    OBDDisconnected,
    OBDFaultDetected,  // data: DTC count
    OBDFaultCleared,
    VehicleSelected,   // data: vehicle index
    VehicleAdded,
    VehicleRemoved,

    // System state
    ThemeChanged,      // accent color changed
    LanguageLevelChanged, // ALE level changed
    SoundToggled,
    NetworkConnected,
    NetworkDisconnected,

    // Storage
    FileSaved,
    FileDeleted,
    GarageSynced,
    DiskSaved,

    // Notifications
    NotificationPosted,
    NotificationDismissed,

    // Search
    SearchOpened,
    SearchClosed,
    SearchQueryChanged,

    // Input
    KeyboardShortcut,  // data: shortcut ID
}

// ── Event ─────────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct Event {
    pub kind:      EventKind,
    pub data:      u64,          // optional payload (index, count, etc.)
    pub source_id: &'static str, // which subsystem published ("obd", "wm", etc.)
    pub tick:      u64,          // when it was published
}

impl Event {
    pub fn new(kind: EventKind, source: &'static str) -> Self {
        Event { kind, data: 0, source_id: source, tick: crate::timer::ticks() }
    }

    pub fn with_data(mut self, data: u64) -> Self {
        self.data = data;
        self
    }
}

// ── Event Bus ─────────────────────────────────────────────────────────────────

const MAX_EVENTS: usize = 64;

pub struct EventBus {
    queue:  [Option<Event>; MAX_EVENTS],
    head:   usize,
    tail:   usize,
    count:  usize,
    // Recent event log (last 32 events, for NOV AI and diagnostics)
    log:    [Option<Event>; 32],
    log_pos: usize,
}

impl EventBus {
    pub const fn new() -> Self {
        const NONE: Option<Event> = None;
        EventBus {
            queue:   [NONE; MAX_EVENTS],
            head:    0,
            tail:    0,
            count:   0,
            log:     [NONE; 32],
            log_pos: 0,
        }
    }

    /// Publish an event — any subsystem can call this
    pub fn publish(&mut self, event: Event) {
        // Add to log
        self.log[self.log_pos % 32] = Some(event.clone());
        self.log_pos = self.log_pos.wrapping_add(1);

        // Add to queue if space available
        if self.count < MAX_EVENTS {
            self.queue[self.tail] = Some(event);
            self.tail = (self.tail + 1) % MAX_EVENTS;
            self.count += 1;
        }
        // If queue full, oldest event is dropped (tail overwrites head)
    }

    /// Pull the next event from the queue
    pub fn poll(&mut self) -> Option<Event> {
        if self.count == 0 { return None; }
        let event = self.queue[self.head].take();
        self.head  = (self.head + 1) % MAX_EVENTS;
        self.count -= 1;
        event
    }

    /// Peek at the event log (for diagnostics / NOV AI context)
    pub fn recent_events(&self, n: usize) -> Vec<&Event> {
        let mut result = Vec::new();
        let count = n.min(32);
        for i in 0..count {
            let idx = (self.log_pos.wrapping_sub(1 + i)) % 32;
            if let Some(ref e) = self.log[idx] {
                result.push(e);
            }
        }
        result
    }

    pub fn pending(&self) -> usize { self.count }
}

pub static BUS: Mutex<EventBus> = Mutex::new(EventBus::new());

// ── Publish helpers ───────────────────────────────────────────────────────────

pub fn publish(kind: EventKind, source: &'static str) {
    BUS.lock().publish(Event::new(kind, source));
}

pub fn publish_data(kind: EventKind, source: &'static str, data: u64) {
    BUS.lock().publish(Event::new(kind, source).with_data(data));
}

// ── Event Processor ───────────────────────────────────────────────────────────
//
// Called from the main loop every tick.
// Routes events to the correct handlers.

pub fn process_all() {
    // Drain up to 8 events per tick — prevents any single frame from
    // spending too long in event processing
    for _ in 0..8 {
        let event = match BUS.lock().poll() {
            Some(e) => e,
            None    => break,
        };

        handle(&event);
    }
}

fn handle(event: &Event) {
    match event.kind {
        // OBD events → update UI
        EventKind::OBDConnected => {
            crate::ui::request_redraw();
            crate::ncl::notify_info("OBD-II connected.");
            crate::ndl::sound::obd_connect();
        }
        EventKind::OBDDisconnected => {
            crate::ui::request_redraw();
            crate::ncl::notify_warn("OBD-II disconnected.");
        }
        EventKind::OBDFaultDetected => {
            let count = event.data;
            use alloc::format;
            crate::ncl::notify_warn(&format!("{} fault code(s) detected.", count));
            crate::ndl::sound::dtc_found();
            crate::ui::request_redraw();
        }
        EventKind::OBDFaultCleared => {
            crate::ncl::notify_info("Fault codes cleared.");
            crate::ndl::sound::success();
            crate::ui::request_redraw();
        }

        // Vehicle selection → update dashboard
        EventKind::VehicleSelected => {
            crate::ui::request_redraw();
            crate::ndl::sound::car_selected();
        }
        EventKind::VehicleAdded | EventKind::VehicleRemoved => {
            crate::ui::request_redraw();
        }

        // Theme changed → full redraw
        EventKind::ThemeChanged => {
            crate::ui::request_redraw();
        }
        EventKind::LanguageLevelChanged => {
            crate::ui::request_redraw();
        }

        // Network
        EventKind::NetworkConnected => {
            crate::ncl::notify_info("Network connected.");
            crate::ndl::sound::connect();
            crate::ui::request_redraw();
        }
        EventKind::NetworkDisconnected => {
            crate::ncl::notify_warn("Network disconnected.");
            crate::ndl::sound::disconnect();
            crate::ui::request_redraw();
        }

        // Window events → redraw
        EventKind::WindowOpened | EventKind::WindowClosed
        | EventKind::WindowMinimized | EventKind::WindowMaximized
        | EventKind::WindowFocused | EventKind::WindowMoved
        | EventKind::WindowResized => {
            crate::ui::request_redraw();
        }

        // App lifecycle
        EventKind::AppCrashed => {
            use alloc::format;
            crate::ncl::notify_critical("An application crashed.");
            crate::ndl::sound::error();
            crate::serial::print("Platform: App crash event received\n");
        }

        EventKind::GarageSynced => {
            crate::ncl::notify_info("Garage synced to disk.");
            crate::ndl::sound::complete();
        }

        // Shortcut keys
        EventKind::KeyboardShortcut => {
            handle_shortcut(event.data);
        }

        _ => {}
    }
}

fn handle_shortcut(id: u64) {
    match id {
        1 => {
            // Ctrl+Space → Global Search / Command Palette
            crate::ui::nova::open();
        }
        2 => {
            // Ctrl+Shift+I → NDL Inspector
            crate::ndl::inspector::toggle();
            crate::ui::request_redraw();
        }
        _ => {}
    }
}

pub fn init() {
    crate::serial::print("Platform: Event Bus initialized\n");
}
