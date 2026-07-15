//! NovOS Window Manager
//!
//! The WM sits between the desktop and applications.
//! Every visible window is registered here.
//! The WM owns: z-order, focus, move, resize, minimize, maximize, snap.
//!
//! Architecture:
//!   Desktop
//!     └── WM (this module)
//!           ├── Window registry (z-ordered Vec)
//!           ├── Focus manager
//!           ├── Drag/resize state
//!           ├── Snap zones
//!           └── Dock
//!
//! All rendering goes through NDL components.
//! No raw framebuffer calls.

use alloc::vec::Vec;
use alloc::string::String;
use spin::Mutex;
use crate::ndl::{self, color, spacing, component};
use crate::ndl::typography::{self, TypeRole};
use crate::framebuffer::FB;

// ── Window State ──────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum WindowState {
    Normal,
    Minimized,    // in dock, not drawn on desktop
    Maximized,    // fills content area
    SnapLeft,     // left half of screen
    SnapRight,    // right half of screen
}

/// Unique window ID — monotonically increasing
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WinId(pub u32);

/// A window registered with the WM
#[derive(Clone)]
pub struct WmWindow {
    pub id:       WinId,
    pub title:    String,
    pub app_id:   String,     // e.g. "file_explorer", "settings"
    pub workspace: u8,        // 0-indexed workspace ID

    // Geometry — current (may differ from normal_* when maximized/snapped)
    pub x:        i32,
    pub y:        i32,
    pub w:        u32,
    pub h:        u32,

    // Saved normal geometry (restored from maximize/snap)
    pub normal_x: i32,
    pub normal_y: i32,
    pub normal_w: u32,
    pub normal_h: u32,

    pub state:    WindowState,
    pub closable: bool,
    pub resizable: bool,
}

#[derive(Clone)]
pub struct Overlay {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub owner_app_id: String,
}

impl WmWindow {
    pub fn new(id: WinId, title: &str, app_id: &str, x: i32, y: i32, w: u32, h: u32) -> Self {
        WmWindow {
            id,
            title:    String::from(title),
            app_id:   String::from(app_id),
            workspace: crate::wm::active_workspace(),
            x, y, w, h,
            normal_x: x, normal_y: y, normal_w: w, normal_h: h,
            state:    WindowState::Normal,
            closable: true,
            resizable: true,
        }
    }

    /// Content area (below title bar)
    pub fn content_y(&self) -> i32 { self.y + component::TITLEBAR_H as i32 }
    pub fn content_h(&self) -> u32 { self.h.saturating_sub(component::TITLEBAR_H) }
    pub fn content_x(&self) -> i32 { self.x }
    pub fn content_w(&self) -> u32 { self.w }

    pub fn is_visible(&self) -> bool { self.state != WindowState::Minimized }

    /// Hit test — returns where the click landed
    pub fn hit_test(&self, mx: i32, my: i32) -> HitZone {
        if mx < self.x || mx > self.x + self.w as i32
            || my < self.y || my > self.y + self.h as i32 {
            return HitZone::Outside;
        }
        // Title bar zone
        if my < self.y + component::TITLEBAR_H as i32 {
            // Close button — rightmost 20px of titlebar
            let close_x = self.x + self.w as i32 - spacing::MD as i32 - 8;
            if mx >= close_x && mx <= close_x + 14 {
                return HitZone::Close;
            }
            // Min button
            let min_x = close_x - 18;
            if mx >= min_x && mx <= min_x + 14 {
                return HitZone::Minimize;
            }
            // Max button
            let max_x = min_x - 18;
            if mx >= max_x && mx <= max_x + 14 {
                return HitZone::Maximize;
            }
            return HitZone::TitleBar;
        }
        // Resize edges (8px border)
        if self.resizable {
            let r = 8i32;
            let bottom = self.y + self.h as i32;
            let right  = self.x + self.w as i32;
            if my >= bottom - r { return HitZone::ResizeBottom; }
            if mx >= right  - r { return HitZone::ResizeRight; }
            if mx <= self.x + r { return HitZone::ResizeLeft; }
        }
        HitZone::Content
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum HitZone {
    Outside,
    TitleBar,
    Content,
    Close,
    Minimize,
    Maximize,
    ResizeBottom,
    ResizeRight,
    ResizeLeft,
}

// ── Drag / Resize State ───────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
pub enum DragMode {
    None,
    Move  { win_id: WinId, off_x: i32, off_y: i32 },
    ResizeBottom { win_id: WinId, start_h: u32, start_my: i32 },
    ResizeRight  { win_id: WinId, start_w: u32, start_mx: i32 },
    ResizeLeft   { win_id: WinId, start_x: i32, start_w: u32, start_mx: i32 },
}

// ── Window Manager ────────────────────────────────────────────────────────────

pub struct WindowManager {
    windows:      Vec<WmWindow>,  // index 0 = bottom, last = top (focused)
    next_id:      u32,
    drag:         DragMode,
    prev_btn_down: bool,

    // Screen bounds (set at init)
    screen_w:     u32,
    screen_h:     u32,
    content_top:  u32,   // below header
    content_bot:  u32,   // above dock
    active_workspace: u8,
    pub overlay:  Option<Overlay>,
}

impl WindowManager {
    pub const fn new() -> Self {
        WindowManager {
            windows:      Vec::new(),
            next_id:      1,
            drag:         DragMode::None,
            prev_btn_down: false,
            screen_w:     800,
            screen_h:     600,
            content_top:  ndl::component::HEADER_H + 1,
            content_bot:  ndl::component::TASKBAR_H + ndl::component::STATUSBAR_H,
            active_workspace: 0,
            overlay:      None,
        }
    }

    pub fn init(&mut self, w: u32, h: u32) {
        self.screen_w    = w;
        self.screen_h    = h;
        self.content_top = component::HEADER_H + 1;
        self.content_bot = component::TASKBAR_H + component::STATUSBAR_H;
    }

    // ── Registration ─────────────────────────────────────────────────────────

    /// Register a new window. Returns its WinId.
    pub fn open(&mut self, title: &str, app_id: &str, w: u32, h: u32) -> WinId {
        let id = WinId(self.next_id);
        self.next_id += 1;

        // Cascade position — each new window offset from previous
        let count = self.windows.len() as i32;
        let x = 60 + count * 28;
        let y = self.content_top as i32 + 10 + count * 22;

        // Clamp to screen
        let x = x.min((self.screen_w as i32) - w as i32 - 20).max(20);
        let y = y.min((self.screen_h as i32) - h as i32 - self.content_bot as i32 - 20)
                 .max(self.content_top as i32 + 4);

        let win = WmWindow::new(id, title, app_id, x, y, w, h);
        self.windows.push(win);
        self.focus(id);

        crate::ndl::sound::window_open();
        id
    }

    /// Close and remove a window by ID
    pub fn close(&mut self, id: WinId) {
        self.windows.retain(|w| w.id != id);
        crate::ndl::sound::window_close();
        crate::ui::request_redraw();
    }

    /// Get mutable reference to a window
    pub fn get_mut(&mut self, id: WinId) -> Option<&mut WmWindow> {
        self.windows.iter_mut().find(|w| w.id == id)
    }

    /// Get immutable reference
    pub fn get(&self, id: WinId) -> Option<&WmWindow> {
        self.windows.iter().find(|w| w.id == id)
    }

    // ── Focus ─────────────────────────────────────────────────────────────────

    /// Bring window to front and give it focus
    pub fn focus(&mut self, id: WinId) {
        if let Some(idx) = self.windows.iter().position(|w| w.id == id) {
            let win = self.windows.remove(idx);
            self.windows.push(win);
        }
    }

    pub fn focused_id(&self) -> Option<WinId> {
        self.windows.last().map(|w| w.id)
    }

    // ── Overlay ───────────────────────────────────────────────────────────────

    pub fn open_overlay(&mut self, app_id: &str, x: i32, y: i32, w: u32, h: u32) {
        self.overlay = Some(Overlay {
            x, y, w, h,
            owner_app_id: String::from(app_id),
        });
        crate::ui::request_redraw();
    }

    pub fn close_overlay(&mut self) {
        self.overlay = None;
        crate::ui::request_redraw();
    }

    // ── Window Operations ─────────────────────────────────────────────────────

    pub fn minimize(&mut self, id: WinId) {
        if let Some(w) = self.get_mut(id) {
            w.state = WindowState::Minimized;
        }
        crate::ui::request_redraw();
    }

    pub fn set_workspace(&mut self, workspace_index: u8) {
        self.active_workspace = workspace_index;
        crate::ui::request_redraw();
    }

    pub fn active_workspace(&self) -> u8 {
        self.active_workspace
    }

    pub fn maximize(&mut self, id: WinId) {
        let (sw, sh, ct, cb) = (self.screen_w, self.screen_h,
                                 self.content_top, self.content_bot);
        if let Some(w) = self.get_mut(id) {
            if w.state == WindowState::Maximized {
                // Restore
                w.x = w.normal_x;
                w.y = w.normal_y;
                w.w = w.normal_w;
                w.h = w.normal_h;
                w.state = WindowState::Normal;
            } else {
                // Save and maximize
                w.normal_x = w.x;
                w.normal_y = w.y;
                w.normal_w = w.w;
                w.normal_h = w.h;
                w.x = 0;
                w.y = ct as i32;
                w.w = sw;
                w.h = sh - ct - cb;
                w.state = WindowState::Maximized;
            }
        }
        crate::ndl::sound::click();
        crate::ui::request_redraw();
    }

    pub fn snap_left(&mut self, id: WinId) {
        let (sw, sh, ct, cb) = (self.screen_w, self.screen_h,
                                 self.content_top, self.content_bot);
        if let Some(w) = self.get_mut(id) {
            w.normal_x = w.x; w.normal_y = w.y;
            w.normal_w = w.w; w.normal_h = w.h;
            w.x = 0;
            w.y = ct as i32;
            w.w = sw / 2;
            w.h = sh - ct - cb;
            w.state = WindowState::SnapLeft;
        }
        crate::ui::request_redraw();
    }

    pub fn snap_right(&mut self, id: WinId) {
        let (sw, sh, ct, cb) = (self.screen_w, self.screen_h,
                                 self.content_top, self.content_bot);
        if let Some(w) = self.get_mut(id) {
            w.normal_x = w.x; w.normal_y = w.y;
            w.normal_w = w.w; w.normal_h = w.h;
            w.x = (sw / 2) as i32;
            w.y = ct as i32;
            w.w = sw / 2;
            w.h = sh - ct - cb;
            w.state = WindowState::SnapRight;
        }
        crate::ui::request_redraw();
    }

    pub fn restore(&mut self, id: WinId) {
        if let Some(w) = self.get_mut(id) {
            if w.state == WindowState::Minimized {
                w.state = WindowState::Normal;
                crate::ui::request_redraw();
            }
        }
    }

    // ── Mouse Input ───────────────────────────────────────────────────────────

    pub fn handle_mouse(&mut self, mx: i32, my: i32, btn_down: bool) {
        let just_pressed  = btn_down && !self.prev_btn_down;
        let just_released = !btn_down && self.prev_btn_down;
        
        // Handle overlay click-away dismissal
        if just_pressed {
            if let Some(overlay) = self.overlay.clone() {
                if mx >= overlay.x && mx <= overlay.x + overlay.w as i32 &&
                   my >= overlay.y && my <= overlay.y + overlay.h as i32 {
                    // Clicked inside overlay. Allow apps to process it by returning early.
                    self.prev_btn_down = btn_down;
                    return;
                } else {
                    // Clicked outside overlay. Dismiss and swallow click.
                    self.close_overlay();
                    self.prev_btn_down = btn_down;
                    return;
                }
            }
        }

        self.prev_btn_down = btn_down;

        // Release drag
        if just_released {
            if let DragMode::Move { win_id, .. } = self.drag {
                // Check snap zones on release
                self.check_snap_release(win_id, mx, my);
            }
            self.drag = DragMode::None;
            return;
        }

        // Continue drag
        if btn_down {
            match self.drag {
                DragMode::Move { win_id, off_x, off_y } => {
                    let (ct, sw, sh, cb) = (self.content_top as i32, self.screen_w as i32,
                                             self.screen_h as i32, self.content_bot as i32);
                    if let Some(w) = self.get_mut(win_id) {
                        if w.state == WindowState::Maximized || w.state == WindowState::SnapLeft
                            || w.state == WindowState::SnapRight {
                            // Unmaximize on drag
                            w.w = w.normal_w;
                            w.h = w.normal_h;
                            w.state = WindowState::Normal;
                        }
                        w.x = (mx - off_x).max(-(w.w as i32 / 2)).min(sw - w.w as i32 / 2);
                        w.y = (my - off_y).max(ct).min(sh - cb - 30);
                    }
                    crate::ui::request_redraw();
                    return;
                }
                DragMode::ResizeBottom { win_id, start_h, start_my } => {
                    let delta = my - start_my;
                    let min_h = 120u32;
                    let max_h = self.screen_h - self.content_top - self.content_bot;
                    if let Some(w) = self.get_mut(win_id) {
                        w.h = ((start_h as i32 + delta) as u32).max(min_h).min(max_h);
                    }
                    crate::ui::request_redraw();
                    return;
                }
                DragMode::ResizeRight { win_id, start_w, start_mx } => {
                    let delta = mx - start_mx;
                    let min_w = 240u32;
                    let max_w = self.screen_w - 40;
                    if let Some(w) = self.get_mut(win_id) {
                        w.w = ((start_w as i32 + delta) as u32).max(min_w).min(max_w);
                    }
                    crate::ui::request_redraw();
                    return;
                }
                DragMode::ResizeLeft { win_id, start_x, start_w, start_mx } => {
                    let delta = mx - start_mx;
                    let min_w = 240u32;
                    if let Some(w) = self.get_mut(win_id) {
                        let new_w = ((start_w as i32 - delta) as u32).max(min_w);
                        w.x = start_x + (start_w as i32 - new_w as i32);
                        w.w = new_w;
                    }
                    crate::ui::request_redraw();
                    return;
                }
                DragMode::None => {}
            }
        }

        // New click
        if just_pressed {
            if crate::ndl::inspector::is_visible() && crate::ndl::inspector::handle_click(mx as u32, my as u32) {
                return;
            }

            // Hit test windows in reverse z-order (top first)
            let mut hit_id: Option<WinId> = None;
            let mut hit_zone = HitZone::Outside;

            for win in self.windows.iter().rev() {
                if !win.is_visible() { continue; }
                let zone = win.hit_test(mx, my);
                if zone != HitZone::Outside {
                    hit_id   = Some(win.id);
                    hit_zone = zone;
                    break;
                }
            }

            if let Some(id) = hit_id {
                self.focus(id);
                let win = self.get(id).cloned();
                if let Some(w) = win {
                    match hit_zone {
                        HitZone::Close    => { self.close(id); }
                        HitZone::Minimize => { self.minimize(id); }
                        HitZone::Maximize => { self.maximize(id); }
                        HitZone::TitleBar => {
                            self.drag = DragMode::Move {
                                win_id: id,
                                off_x:  mx - w.x,
                                off_y:  my - w.y,
                            };
                        }
                        HitZone::ResizeBottom => {
                            self.drag = DragMode::ResizeBottom {
                                win_id: id, start_h: w.h, start_my: my,
                            };
                        }
                        HitZone::ResizeRight => {
                            self.drag = DragMode::ResizeRight {
                                win_id: id, start_w: w.w, start_mx: mx,
                            };
                        }
                        HitZone::ResizeLeft => {
                            self.drag = DragMode::ResizeLeft {
                                win_id: id, start_x: w.x,
                                start_w: w.w, start_mx: mx,
                            };
                        }
                        HitZone::Content => {
                            // Route to app
                            crate::apps::handle_click(mx as u32, my as u32);
                        }
                        HitZone::Outside => {}
                    }
                }
                crate::ui::request_redraw();
            } else {
                // Click on desktop
                crate::apps::handle_click(mx as u32, my as u32);
            }
        }
    }

    fn check_snap_release(&mut self, id: WinId, mx: i32, _my: i32) {
        let sw = self.screen_w as i32;
        let snap_zone = 8i32;
        if mx <= snap_zone {
            self.snap_left(id);
        } else if mx >= sw - snap_zone {
            self.snap_right(id);
        }
    }

    // ── Keyboard Routing ──────────────────────────────────────────────────────

    pub fn handle_key(&mut self, c: u8) {
        // Route to focused window's app
        if let Some(_id) = self.focused_id() {
            crate::apps::handle_key(c);
        }
    }

    // ── Rendering ─────────────────────────────────────────────────────────────

    pub fn draw(&self) {
        let fb = FB.lock();
        if !fb.ready { return; }

        let focused_id = self.focused_id();

        for win in &self.windows {
            if !win.is_visible() { continue; }

            let is_focused = Some(win.id) == focused_id;
            let acc   = ndl::accent();
            let border = if is_focused { acc } else { color::BORDER_MID };

            // Window background
            if win.x >= 0 && win.y >= 0
                && (win.x as u32) < fb.width && (win.y as u32) < fb.height {

                let wx = win.x as u32;
                let wy = win.y as u32;

                crate::ndl::draw_panel(&fb, wx, wy, win.w, win.h,
                    color::SURFACE_1, border);

                // Title bar
                fb.fill_rect(wx, wy, win.w, component::TITLEBAR_H, color::SURFACE_3);
                fb.hline(wx, wy + component::TITLEBAR_H, win.w, if is_focused { acc } else { color::BORDER_MID });

                // Title text
                let ty = wy + (component::TITLEBAR_H - TypeRole::Body.char_height()) / 2;
                typography::body(&fb, wx + spacing::MD, ty, &win.title,
                    if is_focused { color::TEXT_PRIMARY } else { color::TEXT_SECONDARY });

                // Window controls — right side
                let ctrl_y = wy + component::TITLEBAR_H / 2 - 4;
                let close_x = wx + win.w - spacing::MD - 8;

                // Close — accent color
                fb.fill_rect(close_x, ctrl_y, 8, 8, if is_focused { acc } else { color::BORDER_MID });
                // Minimize — subtle
                fb.fill_rect(close_x - 16, ctrl_y, 8, 8, color::BORDER_STRONG);
                // Maximize — subtle
                fb.fill_rect(close_x - 32, ctrl_y, 8, 8, color::BORDER_STRONG);

                // State badge
                let state_str = match win.state {
                    WindowState::Maximized  => " MAX ",
                    WindowState::SnapLeft   => " <<< ",
                    WindowState::SnapRight  => " >>> ",
                    _ => "",
                };
                if !state_str.is_empty() {
                    let bx = wx + win.w / 2 - state_str.len() as u32 * 4;
                    typography::caption(&fb, bx, ty, state_str);
                }

                // Resize handle indicator (bottom-right corner)
                if win.resizable && win.state == WindowState::Normal {
                    let rx = wx + win.w - 10;
                    let ry = wy + win.h - 10;
                    if rx + 8 < fb.width && ry + 8 < fb.height {
                        fb.put_pixel(rx,   ry+4, color::BORDER_STRONG);
                        fb.put_pixel(rx+2, ry+2, color::BORDER_STRONG);
                        fb.put_pixel(rx+4, ry,   color::BORDER_STRONG);
                        fb.put_pixel(rx+4, ry+4, color::BORDER_STRONG);
                    }
                }
            }
        }
    }

    // ── Dock / Taskbar ────────────────────────────────────────────────────────

    pub fn draw_dock(&self) {
        let fb = FB.lock();
        if !fb.ready { return; }

        let sw = self.screen_w;
        let sh = self.screen_h;
        let dock_h = component::TASKBAR_H;
        let dock_y = sh - component::STATUSBAR_H - dock_h;

        // Dock background
        fb.fill_rect(0, dock_y, sw, dock_h, color::SURFACE_1);
        fb.hline(0, dock_y, sw, color::BORDER_SUBTLE);

        let focused_id = self.focused_id();
        let acc = ndl::accent();

        let mut cx = spacing::MD;
        for win in &self.windows {
            let title_short: &str = if win.title.len() > 12 {
                &win.title[..12]
            } else {
                &win.title
            };

            let btn_w = title_short.len() as u32 * TypeRole::Body.char_width()
                + spacing::MD * 2;
            let btn_h = dock_h - spacing::SM * 2;
            let btn_y = dock_y + spacing::SM;

            let is_focused   = Some(win.id) == focused_id;
            let is_minimized = win.state == WindowState::Minimized;

            let bg = if is_focused { color::SURFACE_3 } else { color::SURFACE_2 };
            let fg = if is_focused { acc } else {
                if is_minimized { color::TEXT_TERTIARY } else { color::TEXT_SECONDARY }
            };
            let border = if is_focused { acc } else { color::BORDER_SUBTLE };

            fb.fill_rect(cx, btn_y, btn_w, btn_h, bg);
            fb.draw_rect(cx, btn_y, btn_w, btn_h, border);
            typography::body(&fb, cx + spacing::SM, btn_y + (btn_h - TypeRole::Body.char_height()) / 2,
                title_short, fg);

            // Running indicator dot below button
            if win.state != WindowState::Minimized {
                let dot_x = cx + btn_w / 2 - 2;
                let dot_y = btn_y + btn_h + 2;
                if dot_y + 3 < sh {
                    fb.fill_rect(dot_x, dot_y, 4, 3, acc);
                }
            }

            cx += btn_w + spacing::XS;
        }
    }

    // ── Queries ───────────────────────────────────────────────────────────────

    pub fn window_count(&self) -> usize { self.windows.len() }

    pub fn is_empty(&self) -> bool { self.windows.is_empty() }

    pub fn find_by_app(&self, app_id: &str) -> Option<WinId> {
        self.windows.iter().find(|w| w.app_id == app_id).map(|w| w.id)
    }
}

// ── Global WM instance ────────────────────────────────────────────────────────

pub static WM: Mutex<WindowManager> = Mutex::new(WindowManager::new());

// ── Public API ────────────────────────────────────────────────────────────────

pub fn init(w: u32, h: u32) {
    WM.lock().init(w, h);
    crate::serial::print("WM: Window Manager initialized\n");
}

/// Open a new window — returns WinId
pub fn open(title: &str, app_id: &str, w: u32, h: u32) -> WinId {
    WM.lock().open(title, app_id, w, h)
}

/// Close window by ID
pub fn close(id: WinId) {
    WM.lock().close(id);
}

/// Minimize to dock
pub fn minimize(id: WinId) { WM.lock().minimize(id); }

/// Toggle maximize
pub fn maximize(id: WinId) { WM.lock().maximize(id); }

/// Focus + bring to front
pub fn focus(id: WinId) { WM.lock().focus(id); }

/// Draw all windows (call after desktop background, before cursor)
pub fn draw() {
    WM.lock().draw();
    WM.lock().draw_dock();
}

/// Route mouse event through WM
pub fn handle_mouse(mx: i32, my: i32, btn_down: bool) {
    WM.lock().handle_mouse(mx, my, btn_down);
}

/// Route keypress to focused window
pub fn handle_key(c: u8) {
    WM.lock().handle_key(c);
}

/// Find window registered to an app_id
pub fn find_by_app(app_id: &str) -> Option<WinId> {
    WM.lock().find_by_app(app_id)
}

/// Get window geometry (for app content rendering)
pub fn get_geometry(id: WinId) -> Option<(i32, i32, u32, u32)> {
    WM.lock().get(id).map(|w| (w.x, w.y, w.w, w.h))
}

/// Get content area (below title bar)
pub fn get_content_area(id: WinId) -> Option<(u32, u32, u32, u32)> {
    WM.lock().get(id).map(|w| {
        let cx = w.x.max(0) as u32;
        let cy = w.content_y().max(0) as u32;
        (cx, cy, w.content_w(), w.content_h())
    })
}

pub fn active_workspace() -> u8 {
    WM.lock().active_workspace()
}

pub fn set_workspace(workspace_index: u8) {
    WM.lock().set_workspace(workspace_index);
}
