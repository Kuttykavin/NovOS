use alloc::vec::Vec;
use alloc::string::String;
use spin::Mutex;
use crate::ndl::{self, color, spacing, component};
use crate::ndl::typography::{self, TypeRole};
use crate::framebuffer::FB;

#[derive(Clone, PartialEq)]
pub enum DockSection {
    Pinned,
    Running,
    Recent,
}

#[derive(Clone)]
pub struct DockItem {
    pub id: String,
    pub icon: &'static str,
    pub name: String,
    pub section: DockSection,
    pub is_active: bool,
}

pub struct DockState {
    pub items: Vec<DockItem>,
    pub hovered: Option<usize>,
}

impl DockState {
    pub const fn new() -> Self {
        DockState {
            items: Vec::new(),
            hovered: None,
        }
    }

    pub fn init(&mut self) {
        // M11: Dynamically load from Application Registry
        let apps = crate::runtime::registry::list_apps();
        for app in apps {
            let section = match app.id.as_str() {
                "nov.settings" | "nov.files" => DockSection::Pinned,
                _ => DockSection::Running, // Default to running for now
            };
            self.items.push(DockItem {
                id: app.id.clone(),
                icon: "A", // Placeholder icon until asset system loads icons
                name: app.name.clone(),
                section,
                is_active: false,
            });
        }
    }
}

pub static DOCK: Mutex<DockState> = Mutex::new(DockState::new());

pub fn init() {
    DOCK.lock().init();
}

pub fn draw() {
    let mut s = DOCK.lock();
    let reg_apps = crate::runtime::registry::list_apps();
    if s.items.len() != reg_apps.len() {
        s.items.clear();
        for app in reg_apps {
            let section = match app.id.as_str() {
                "nov.settings" | "nov.files" => DockSection::Pinned,
                _ => DockSection::Running,
            };
            s.items.push(DockItem {
                id: app.id.clone(),
                icon: "A",
                name: app.name.clone(),
                section,
                is_active: false,
            });
        }
        crate::ui::request_redraw();
    }
    let items = s.items.clone();
    let hovered = s.hovered;
    drop(s);

    let fb = FB.lock();
    if !fb.ready { return; }
    let sw = fb.width;
    let sh = fb.height;

    let item_size = 48u32;
    let gap = spacing::MD;
    let total_w = items.len() as u32 * item_size + (items.len() as u32 - 1) * gap + spacing::LG * 2;
    let total_h = item_size + spacing::MD * 2;

    let px = (sw - total_w) / 2;
    let py = sh - total_h - spacing::LG;

    let acc = ndl::accent();

    // Fake Glassmorphism background for Dock
    // Dark surface with a subtle border
    crate::ndl::draw_panel(&fb, px, py, total_w, total_h, color::SURFACE_2, acc);

    // Draw Items
    let mut cx = px + spacing::LG;
    let mut last_section = DockSection::Pinned;

    for (i, item) in items.iter().enumerate() {
        // Draw separator between sections
        if item.section != last_section {
            fb.vline(cx - gap / 2, py + spacing::MD, item_size, color::BORDER_SUBTLE);
            last_section = item.section.clone();
        }

        let is_hovered = hovered == Some(i);
        let cy = if is_hovered { py + spacing::MD - 4 } else { py + spacing::MD };

        // Background of icon
        let bg_col = if is_hovered { color::SURFACE_3 } else { color::SURFACE_1 };
        fb.fill_rect(cx, cy, item_size, item_size, bg_col);

        // Icon text
        typography::heading(&fb, cx + item_size / 2 - 4, cy + item_size / 2 - 8, item.icon, color::TEXT_PRIMARY);

        // Active indicator
        if item.is_active {
            fb.fill_rect(cx + item_size / 2 - 2, py + total_h - 4, 4, 4, acc);
        }

        cx += item_size + gap;
    }
}
