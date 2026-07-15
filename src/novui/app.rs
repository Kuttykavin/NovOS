//! NovUI — App Trait
//!
//! Every NovOS application implements this trait.
//! The app NEVER draws pixels. It describes its UI and responds to events.
//!
//! Pipeline:
//!   App::build() → View Tree → Layout → Renderer → Canvas → Framebuffer
//!
//! Lifecycle hooks are defined NOW so the Lifecycle Manager can call them
//! before dozens of apps depend on a frozen API.
//!
//! Rule: The kernel must never know NovUI exists.
//! Dependency direction: Kernel → Services → NDL → NovUI → Applications

use alloc::string::String;
use crate::novui::view::View;
use crate::novui::state::AppState;
use crate::wm::WinId;

// ── Version ───────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Version { major, minor, patch }
    }
    pub const V1_0_0: Version = Version::new(1, 0, 0);
}

// ── App Identity ──────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AppId(pub String);

impl AppId {
    pub fn new(id: &str) -> Self { AppId(String::from(id)) }
    pub fn as_str(&self) -> &str { &self.0 }
}

// ── App Trait ─────────────────────────────────────────────────────────────────
//
// Every NovOS application implements this.
// API is locked — every hook is defined now to avoid breaking changes later.
//
// "Will this still make sense after the 100th application is built on top of it?"

pub trait App {
    // ── Identity (required) ───────────────────────────────────────────────────

    /// Unique reverse-domain ID. e.g. "nov.garage"
    /// Never changes. Used by ALM, WM, permissions, event routing.
    fn id(&self) -> AppId;

    /// Display title — goes through ALE before shown to user
    fn title(&self) -> &str;

    /// Application version — used by manifest + update system
    fn version(&self) -> Version { Version::V1_0_0 }

    /// Preferred initial window size
    fn window_size(&self) -> (u32, u32) { (680, 440) }

    /// Minimum window size — WM respects this on resize
    fn min_window_size(&self) -> (u32, u32) { (320, 240) }

    // ── UI (required) ─────────────────────────────────────────────────────────

    /// Build the full view tree.
    /// Called: on launch, after any state change that marks dirty.
    /// Must be pure — no side effects. Only reads state, returns View.
    fn build(&self) -> View;

    // ── Events (required) ─────────────────────────────────────────────────────

    /// Handle an app-level event.
    /// Return EventResult to tell the runtime what happened.
    fn on_event(&mut self, event: &AppEvent) -> EventResult;

    // ── Lifecycle hooks (optional — default no-ops) ───────────────────────────
    //
    // These exist NOW so ALM can always call them safely.
    // Apps override only what they need.

    /// Called after the window is created and app is fully initialized.
    /// Good place to load data, subscribe to events.
    fn on_launch(&mut self) {}

    /// Called when the app's window loses focus or is minimized.
    /// Save state, pause animations, reduce CPU usage.
    fn on_suspend(&mut self) {}

    /// Called when the app's window regains focus.
    /// Restore state, resume animations, refresh data.
    fn on_resume(&mut self) {}

    /// Called every frame tick if the app has pending work.
    /// Keep fast — this runs on the main loop.
    fn on_tick(&mut self) {}

    /// Called before the window closes.
    /// Save state, release resources, clean up.
    fn shutdown(&mut self) {}

    /// Called if the app crashed and is being restarted by ALM.
    /// Use to reset to a safe state.
    fn on_crash_recovery(&mut self) {
        // Default: do nothing, ALM will call on_launch next
    }
}

// ── App Event ─────────────────────────────────────────────────────────────────

#[derive(Clone)]
pub enum AppEvent {
    // Raw input (before hit testing)
    KeyPressed(u8),
    KeyReleased(u8),
    MouseMoved  { x: u32, y: u32 },
    MousePressed  { x: u32, y: u32, button: MouseButton },
    MouseReleased { x: u32, y: u32, button: MouseButton },

    // Widget interactions (after hit testing by the runtime)
    Clicked(WidgetId),
    DoubleClicked(WidgetId),
    TextChanged  { widget: WidgetId, value: String },
    IndexChanged { widget: WidgetId, index: usize },
    ValueChanged { widget: WidgetId, value: u32 },   // slider, gauge
    Toggled      { widget: WidgetId, on: bool },

    // Window
    Focused,
    Unfocused,
    Resized { w: u32, h: u32 },
    CloseRequested,
    OverlayClickAway,

    // System (from Event Bus — apps subscribe to what they need)
    OBDConnected,
    OBDDisconnected,
    OBDFaultDetected { count: u32 },
    VehicleChanged   { index: usize },
    ThemeChanged,
    NetworkChanged   { online: bool },
    Tick,
}

#[derive(Clone, Copy, PartialEq)]
pub enum MouseButton { Left, Right, Middle }

/// Unique ID for a widget in the current view tree.
/// Generated by the layout engine. Stable across rebuilds for same structure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WidgetId(pub u32);

impl WidgetId {
    pub const NONE: WidgetId = WidgetId(0);
}

// ── Event Result ──────────────────────────────────────────────────────────────

pub enum EventResult {
    /// State changed — runtime will rebuild view tree
    Rebuild,
    /// Handled — no rebuild needed
    Handled,
    /// Not handled — runtime may pass to another handler
    Ignored,
}

// ── App Runner ────────────────────────────────────────────────────────────────
//
// The NovUI runtime that manages a single app instance.
// Calls build(), layout, render, routes events to the app.
// The app never sees the runner directly.

pub struct AppRunner {
    pub id:    AppId,
    pub win_id: Option<WinId>,
    pub dirty: bool,
    pub focus: crate::novui::focus::FocusManager,
    pub last_w: u32,
    pub last_h: u32,
}

impl AppRunner {
    pub fn new(id: AppId) -> Self {
        AppRunner {
            id,
            win_id: None,
            dirty:  true,
            focus:  crate::novui::focus::FocusManager::new(),
            last_w: 0,
            last_h: 0,
        }
    }

    pub fn mark_dirty(&mut self) { self.dirty = true; }

    pub fn open_window(&mut self, title: &str, w: u32, h: u32) {
        let translated = crate::ncl::translate(title);
        let win_id = crate::wm::open(&translated, self.id.as_str(), w, h);
        self.win_id = Some(win_id);
    }

    pub fn close_window(&mut self) {
        if let Some(id) = self.win_id.take() {
            crate::wm::close(id);
        }
    }

    pub fn frame(&mut self, app: &mut dyn App) {
        let win_id = match self.win_id { Some(id) => id, None => return };
        let (cx, cy, cw, ch) = match crate::wm::get_content_area(win_id) {
            Some(c) => c, None => return,
        };

        if cw != self.last_w || ch != self.last_h {
            self.last_w = cw;
            self.last_h = ch;
            // dispatch() calls app.on_event, which might mark self.dirty = true
            self.dispatch(app, AppEvent::Resized { w: cw, h: ch });
        }

        if !self.dirty { return; }
        self.dirty = false;

        // 1. Build
        let view = app.build();

        // 2. Layout
        let mut layout_ctx = crate::novui::layout::LayoutContext::new(cx, cy, cw, ch);
        let laid_out = crate::novui::layout::compute(&view, &mut layout_ctx);

        // 3. Discover focusable widgets (RFC-0006)
        let focusable = crate::novui::focus::collect_focusable(&laid_out);
        self.focus.set_focusable(focusable);

        // 4. Render
        let canvas = crate::platform::renderer::ClippedCanvas::new(cx, cy, cw, ch);
        crate::novui::render::paint(&laid_out, &canvas);
    }

    /// Deliver an event to the app and handle the result
    pub fn dispatch(&mut self, app: &mut dyn App, event: AppEvent) {
        match app.on_event(&event) {
            EventResult::Rebuild => self.mark_dirty(),
            EventResult::Handled => {}
            EventResult::Ignored => {}
        }
    }

    /// Handle a raw keyboard byte with full focus rules (RFC-0006)
    pub fn handle_key(&mut self, app: &mut dyn App, c: u8) {
        match c {
            0x09 => {
                // Tab — advance focus
                self.focus.focus_next();
                self.mark_dirty();
            }
            0x0D => {
                // Enter — activate focused widget
                if let Some(id) = self.focus.focused_id() {
                    self.dispatch(app, AppEvent::Clicked(WidgetId(id)));
                } else {
                    self.dispatch(app, AppEvent::KeyPressed(c));
                }
            }
            0x1B => {
                // Escape — clear focus, pass to app
                self.focus.clear();
                self.dispatch(app, AppEvent::KeyPressed(c));
            }
            _ => {
                self.dispatch(app, AppEvent::KeyPressed(c));
            }
        }
    }
}
