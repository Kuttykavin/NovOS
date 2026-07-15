//! NDL Inspector
//!
//! Like browser DevTools for NovOS UI.
//! Activated with Ctrl+Shift+I
//!
//! Shows for any UI element:
//!   Component type
//!   Position and size (x, y, w, h)
//!   Colors in use (bg, border, text)
//!   Spacing applied
//!   Type role
//!   Motion timing
//!   NDL version compliance
//!
//! The Inspector is built using NDL components itself —
//! it is the best demonstration of the design system in action.

use spin::Mutex;
use crate::framebuffer::FB;
use crate::ndl::{color, spacing, component};
use crate::ndl::typography::{self, TypeRole};
use crate::ndl::components;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;

// ── Inspector State ───────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
pub enum InspectorTab {
    UI,
    Runtime,
    Services,
    IPC,
}

pub struct InspectorState {
    pub visible:    bool,
    pub active_tab: InspectorTab,
    pub inspecting: Option<InspectedElement>,
    pub hover_x:    u32,
    pub hover_y:    u32,
}

impl InspectorState {
    pub const fn new() -> Self {
        InspectorState {
            visible:    false,
            active_tab: InspectorTab::UI,
            inspecting: None,
            hover_x:    0,
            hover_y:    0,
        }
    }
}

pub static INSPECTOR: Mutex<InspectorState> = Mutex::new(InspectorState::new());

// ── Inspected Element ─────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct InspectedElement {
    pub component:   &'static str,
    pub x:           u32,
    pub y:           u32,
    pub w:           u32,
    pub h:           u32,
    pub bg_color:    u32,
    pub border_color: u32,
    pub text_color:  u32,
    pub type_role:   &'static str,
    pub padding:     u32,
    pub ndl_version: &'static str,
    pub notes:       &'static str,
}

impl InspectedElement {
    pub fn window(x: u32, y: u32, w: u32, h: u32) -> Self {
        InspectedElement {
            component:    "NDL::Window",
            x, y, w, h,
            bg_color:     color::SURFACE_1,
            border_color: color::BORDER_MID,
            text_color:   color::TEXT_PRIMARY,
            type_role:    "Body (title)",
            padding:      spacing::MD,
            ndl_version:  "NDL 1.0",
            notes:        "Titlebar: 36px. Accent underline. 3 control dots.",
        }
    }

    pub fn card(x: u32, y: u32, w: u32, h: u32, selected: bool) -> Self {
        InspectedElement {
            component:    "NDL::Card",
            x, y, w, h,
            bg_color:     if selected { color::SURFACE_2 } else { color::SURFACE_1 },
            border_color: if selected { crate::ndl::accent() } else { color::BORDER_SUBTLE },
            text_color:   color::TEXT_PRIMARY,
            type_role:    "Body",
            padding:      spacing::LG,
            ndl_version:  "NDL 1.0",
            notes:        "3px accent left strip when selected.",
        }
    }

    pub fn button(x: u32, y: u32, w: u32) -> Self {
        InspectedElement {
            component:    "NDL::Button",
            x, y, w,
            h:            component::BTN_H,
            bg_color:     crate::ndl::accent(),
            border_color: crate::ndl::accent(),
            text_color:   color::TEXT_INVERSE,
            type_role:    "Body",
            padding:      spacing::MD,
            ndl_version:  "NDL 1.0",
            notes:        "Height: 36px. Radius: 4px.",
        }
    }
}

// ── Toggle ────────────────────────────────────────────────────────────────────

pub fn toggle() {
    let mut inspector = INSPECTOR.lock();
    inspector.visible = !inspector.visible;
    if inspector.visible {
        crate::serial::print("NDL Inspector: OPEN (Ctrl+Shift+I to close)\n");
    }
}

pub fn is_visible() -> bool {
    INSPECTOR.lock().visible
}

// ── Inspect at position ───────────────────────────────────────────────────────

pub fn inspect_at(x: u32, y: u32) {
    // For now, generate a synthetic inspection of the element likely at that position.
    // In a full window manager, this would hit-test against the component tree.
    let element = InspectedElement {
        component:    "NDL::Element",
        x, y,
        w: 200, h: 40,
        bg_color:     color::SURFACE_1,
        border_color: color::BORDER_MID,
        text_color:   color::TEXT_PRIMARY,
        type_role:    "Body",
        padding:      spacing::MD,
        ndl_version:  "NDL 1.0",
        notes:        "Click to inspect specific components.",
    };
    INSPECTOR.lock().inspecting = Some(element);
}

// ── Render Inspector Panel ────────────────────────────────────────────────────

pub fn draw() {
    if !is_visible() { return; }

    let fb = FB.lock();
    if !fb.ready { return; }

    let w = fb.width;
    let h = fb.height;

    // Panel — right side, full height
    let panel_w = 280u32;
    let panel_x = w - panel_w;
    let acc = crate::ndl::accent();

    // Background
    fb.fill_rect(panel_x, 0, panel_w, h, color::SURFACE_2);
    fb.vline(panel_x, 0, h, acc);

    // Header
    fb.fill_rect(panel_x, 0, panel_w, component::TITLEBAR_H, color::SURFACE_3);
    fb.hline(panel_x, component::TITLEBAR_H, panel_w, acc);
    typography::body(&fb, panel_x + spacing::MD,
        (component::TITLEBAR_H - TypeRole::Body.char_height()) / 2,
        "NDL INSPECTOR", acc);
    typography::caption(&fb, panel_x + panel_w - 80,
        (component::TITLEBAR_H - TypeRole::Body.char_height()) / 2,
        "Ctrl+Shift+I");

    // Tabs
    let tab_w = panel_w / 4;
    let tabs = [
        (InspectorTab::UI, "UI"),
        (InspectorTab::Runtime, "Run"),
        (InspectorTab::Services, "Svc"),
        (InspectorTab::IPC, "IPC"),
    ];

    let mut y = component::TITLEBAR_H;
    let active_tab = INSPECTOR.lock().active_tab;

    for (i, (tab, label)) in tabs.iter().enumerate() {
        let tx = panel_x + (i as u32 * tab_w);
        let bg = if *tab == active_tab { color::SURFACE_1 } else { color::SURFACE_3 };
        fb.fill_rect(tx, y, tab_w, 30, bg);
        if *tab == active_tab {
            fb.hline(tx, y + 28, tab_w, acc);
        }
        typography::caption(&fb, tx + spacing::SM, y + 8, label);
    }
    
    y += 30 + spacing::MD;

    match active_tab {
        InspectorTab::UI => draw_ui_tab(&fb, panel_x, panel_w, y),
        InspectorTab::Runtime => draw_runtime_tab(&fb, panel_x, panel_w, y),
        InspectorTab::Services => draw_services_tab(&fb, panel_x, panel_w, y),
        InspectorTab::IPC => draw_ipc_tab(&fb, panel_x, panel_w, y),
    }

    // Footer
    let footer_y = h - component::STATUSBAR_H;
    fb.fill_rect(panel_x, footer_y, panel_w, component::STATUSBAR_H, color::SURFACE_3);
    fb.hline(panel_x, footer_y, panel_w, color::BORDER_SUBTLE);
    typography::caption(&fb, panel_x + spacing::SM, footer_y + 6, "NDL 1.0 | NovOS Design Language");
}

fn draw_ui_tab(fb: &crate::framebuffer::Framebuffer, panel_x: u32, panel_w: u32, mut y: u32) {
    let acc = crate::ndl::accent();

    // NDL Version
    typography::caption(fb, panel_x + spacing::MD, y, "VERSION");
    y += TypeRole::Caption.line_height();
    typography::body(fb, panel_x + spacing::MD, y, crate::ndl::principles::version(), acc);
    y += TypeRole::Body.line_height() + spacing::MD;

    components::divider(fb, panel_x + spacing::MD, y, panel_w - spacing::MD * 2);
    y += spacing::MD;

    // Accent section
    typography::caption(fb, panel_x + spacing::MD, y, "ACCENT COLOR");
    y += TypeRole::Caption.line_height();
    let acc_name = crate::ndl::ACCENT.lock().name();
    let acc_val = crate::ndl::accent();
    fb.fill_rect(panel_x + spacing::MD, y + 2, 12, 12, acc_val);
    typography::body(fb, panel_x + spacing::MD + 18, y, acc_name, color::TEXT_PRIMARY);
    y += TypeRole::Body.line_height() + spacing::MD;

    components::divider(fb, panel_x + spacing::MD, y, panel_w - spacing::MD * 2);
    y += spacing::MD;

    // Color palette swatch display
    typography::caption(fb, panel_x + spacing::MD, y, "SURFACE PALETTE");
    y += TypeRole::Caption.line_height();
    let surfaces = [
        (color::VOID,      "VOID"),
        (color::SURFACE_0, "SURFACE 0"),
        (color::SURFACE_1, "SURFACE 1"),
        (color::SURFACE_2, "SURFACE 2"),
        (color::SURFACE_3, "SURFACE 3"),
    ];
    for (col, name) in &surfaces {
        fb.fill_rect(panel_x + spacing::MD, y + 2, 12, 10, *col);
        fb.draw_rect(panel_x + spacing::MD, y + 2, 12, 10, color::BORDER_SUBTLE);
        typography::caption(fb, panel_x + spacing::MD + 18, y + 1, name);
        y += TypeRole::Caption.line_height() + spacing::XS;
    }
    y += spacing::SM;

    components::divider(fb, panel_x + spacing::MD, y, panel_w - spacing::MD * 2);
    y += spacing::MD;

    // Spacing scale
    typography::caption(fb, panel_x + spacing::MD, y, "SPACING SCALE");
    y += TypeRole::Caption.line_height();
    let scales = [
        (crate::ndl::spacing::XS,  "XS  = 4px"),
        (crate::ndl::spacing::SM,  "SM  = 8px"),
        (crate::ndl::spacing::MD,  "MD  = 16px"),
        (crate::ndl::spacing::LG,  "LG  = 24px"),
        (crate::ndl::spacing::XL,  "XL  = 40px"),
    ];
    for (size, label) in &scales {
        fb.fill_rect(panel_x + spacing::MD, y + 4, *size, 8, acc);
        let lx = panel_x + spacing::MD + crate::ndl::spacing::XL + spacing::SM;
        typography::caption(fb, lx, y, label);
        y += TypeRole::Caption.line_height() + spacing::XS;
    }
    y += spacing::SM;

    components::divider(fb, panel_x + spacing::MD, y, panel_w - spacing::MD * 2);
    y += spacing::MD;

    // Motion timing
    typography::caption(fb, panel_x + spacing::MD, y, "MOTION TIMING");
    y += TypeRole::Caption.line_height();
    let motions = [
        "MICRO      50ms  — hover",
        "FAST       100ms — dropdown",
        "STANDARD   200ms — window",
        "DELIBERATE 300ms — tab",
        "CINEMATIC  1000ms — boot",
    ];
    for m in &motions {
        typography::caption(fb, panel_x + spacing::MD, y, m);
        y += TypeRole::Caption.line_height() + spacing::XS;
    }
    y += spacing::SM;

    // Inspected element (if any)
    if let Some(el) = &INSPECTOR.lock().inspecting.clone() {
        components::divider(fb, panel_x + spacing::MD, y, panel_w - spacing::MD * 2);
        y += spacing::MD;

        typography::caption(fb, panel_x + spacing::MD, y, "INSPECTED ELEMENT");
        y += TypeRole::Caption.line_height();
        typography::body(fb, panel_x + spacing::MD, y, el.component, acc);
        y += TypeRole::Body.line_height();

        let pos = format!("x={} y={}  {}x{}", el.x, el.y, el.w, el.h);
        typography::caption(fb, panel_x + spacing::MD, y, &pos);
        y += TypeRole::Caption.line_height();

        fb.fill_rect(panel_x + spacing::MD, y + 2, 12, 10, el.bg_color);
        typography::caption(fb, panel_x + spacing::MD + 18, y, "bg");
        fb.fill_rect(panel_x + spacing::MD + 40, y + 2, 12, 10, el.border_color);
        typography::caption(fb, panel_x + spacing::MD + 58, y, "border");
        y += TypeRole::Caption.line_height();

        typography::caption(fb, panel_x + spacing::MD, y, el.notes);
    }
}

fn draw_runtime_tab(fb: &crate::framebuffer::Framebuffer, panel_x: u32, panel_w: u32, mut y: u32) {
    let acc = crate::ndl::accent();
    typography::caption(fb, panel_x + spacing::MD, y, "REGISTERED APPS");
    y += TypeRole::Caption.line_height();
    
    let apps = crate::runtime::registry::list_apps();
    for app in apps {
        typography::body(fb, panel_x + spacing::MD, y, &app.id, acc);
        y += TypeRole::Body.line_height();
        let info = format!("{} v{}", app.name, app.version);
        typography::caption(fb, panel_x + spacing::MD, y, &info);
        y += TypeRole::Caption.line_height() + spacing::SM;
    }
    
    components::divider(fb, panel_x + spacing::MD, y, panel_w - spacing::MD * 2);
    y += spacing::MD;

    typography::caption(fb, panel_x + spacing::MD, y, "SYSTEM HEAP");
    y += TypeRole::Caption.line_height();
    let heap_used = crate::ik::memory::heap_used() / 1024;
    typography::body(fb, panel_x + spacing::MD, y, &format!("{} KB used", heap_used), color::TEXT_PRIMARY);
    y += TypeRole::Body.line_height() + spacing::MD;

    components::divider(fb, panel_x + spacing::MD, y, panel_w - spacing::MD * 2);
    y += spacing::MD;

    typography::caption(fb, panel_x + spacing::MD, y, "RUNTIME METRICS");
    y += TypeRole::Caption.line_height();

    let m = &crate::runtime::metrics::METRICS;
    let launched = m.apps_launched.load(core::sync::atomic::Ordering::Relaxed);
    let crashed = m.apps_crashed.load(core::sync::atomic::Ordering::Relaxed);
    let ipc_msg = m.ipc_messages.load(core::sync::atomic::Ordering::Relaxed);
    let svcs = m.service_requests.load(core::sync::atomic::Ordering::Relaxed);
    let denied = m.permission_denials.load(core::sync::atomic::Ordering::Relaxed);
    let total_time = m.total_launch_time_ms.load(core::sync::atomic::Ordering::Relaxed);
    let total_frames = m.total_frames.load(core::sync::atomic::Ordering::Relaxed);
    let total_ft = m.total_frame_time_ms.load(core::sync::atomic::Ordering::Relaxed);

    let avg_launch = if launched > 0 { total_time / launched as u64 } else { 0 };
    let avg_ft = if total_frames > 0 { total_ft / total_frames } else { 0 };

    let lines = [
        alloc::format!("Apps Launched: {}", launched),
        alloc::format!("Apps Crashed: {}", crashed),
        alloc::format!("Avg Launch Time: {}ms", avg_launch),
        alloc::format!("IPC Msgs: {}", ipc_msg),
        alloc::format!("Service Req: {}", svcs),
        alloc::format!("Perm Denials: {}", denied),
        alloc::format!("Avg Frame Time: {}ms", avg_ft),
    ];

    for line in &lines {
        typography::body(fb, panel_x + spacing::MD, y, line, color::TEXT_SECONDARY);
        y += TypeRole::Body.line_height() + spacing::XS;
    }
}

fn draw_services_tab(fb: &crate::framebuffer::Framebuffer, panel_x: u32, panel_w: u32, mut y: u32) {
    let acc = crate::ndl::accent();
    typography::caption(fb, panel_x + spacing::MD, y, "BACKGROUND SERVICES");
    y += TypeRole::Caption.line_height();
    
    let services = [
        "Clipboard",
        "MIME Handler",
        "Notifications",
        "Garage Data",
    ];
    for s in &services {
        fb.fill_rect(panel_x + spacing::MD, y + 2, 8, 8, color::SUCCESS);
        typography::body(fb, panel_x + spacing::MD + 14, y, s, acc);
        y += TypeRole::Body.line_height() + spacing::SM;
    }
}

fn draw_ipc_tab(fb: &crate::framebuffer::Framebuffer, panel_x: u32, panel_w: u32, mut y: u32) {
    typography::caption(fb, panel_x + spacing::MD, y, "IPC MESSAGE BUS");
    y += TypeRole::Caption.line_height();
    
    let history = crate::runtime::ipc::get_history();
    if history.is_empty() {
        typography::body(fb, panel_x + spacing::MD, y, "No messages", color::TEXT_PRIMARY);
    } else {
        let acc = crate::ndl::accent();
        for msg in history.iter().rev().take(10) {
            let info = alloc::format!("{} -> {}", msg.sender, msg.target);
            typography::caption(fb, panel_x + spacing::MD, y, &info);
            // Payload size indicator
            fb.fill_rect(panel_x + spacing::MD + 100, y + 2, (msg.payload.len() as u32).min(80), 6, acc);
            y += TypeRole::Caption.line_height() + spacing::XS;
        }
    }
}

pub fn handle_click(mx: u32, my: u32) -> bool {
    if !is_visible() { return false; }
    let fb = FB.lock();
    if !fb.ready { return false; }
    let panel_w = 280u32;
    let panel_x = fb.width - panel_w;
    
    if mx < panel_x {
        return false; // Did not click inspector
    }

    // Check tab clicks
    let tab_w = panel_w / 4;
    let tabs_y = component::TITLEBAR_H;
    if my >= tabs_y && my < tabs_y + 30 {
        let tab_idx = (mx - panel_x) / tab_w;
        let mut st = INSPECTOR.lock();
        match tab_idx {
            0 => st.active_tab = InspectorTab::UI,
            1 => st.active_tab = InspectorTab::Runtime,
            2 => st.active_tab = InspectorTab::Services,
            _ => st.active_tab = InspectorTab::IPC,
        }
        crate::ui::request_redraw();
        return true;
    }

    true // Consumed by inspector panel
}
