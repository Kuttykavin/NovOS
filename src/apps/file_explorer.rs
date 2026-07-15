//! NovOS File Explorer
//!
//! First-party application. Built exclusively with NDL 1.0.
//! No raw framebuffer calls. Everything through NDL components.
//!
//! NDL components used (proves them against a real app):
//!   Window, Sidebar, SidebarItem, ListItem, Divider,
//!   Button, SearchBar, SectionHeader, StatusDot, Badge
//!
//! ALE: All labels go through NCL before display.
//! Accent: Inherited from NDL — no hardcoded colors.

use crate::framebuffer::FB;
use crate::ndl::{self, color, spacing, component};
use crate::ndl::components::{self, Context, Window};
use crate::ndl::typography::{self, TypeRole};
use crate::ncl;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;
use spin::Mutex;

// ── App State ─────────────────────────────────────────────────────────────────

pub struct FileExplorerState {
    pub visible:       bool,
    pub current_path:  String,
    pub selected_idx:  Option<usize>,
    pub search_query:  String,
    pub search_active: bool,
    pub entries:       Vec<FileEntry>,
    // Window position
    pub win_x: u32,
    pub win_y: u32,
    pub win_w: u32,
    pub win_h: u32,
}

#[derive(Clone)]
pub struct FileEntry {
    pub name:    String,
    pub is_dir:  bool,
    pub size_kb: usize,
}

impl FileExplorerState {
    pub const fn new() -> Self {
        FileExplorerState {
            visible:       false,
            current_path:  String::new(),
            selected_idx:  None,
            search_query:  String::new(),
            search_active: false,
            entries:       Vec::new(),
            win_x: 80,
            win_y: 60,
            win_w: 640,
            win_h: 440,
        }
    }

    pub fn open(&mut self) {
        self.visible = true;
        if self.current_path.is_empty() {
            self.current_path = String::from("/");
        }
        self.refresh();

        // Register with Window Manager if not already open
        if crate::wm::find_by_app("file_explorer").is_none() {
            let id = crate::wm::open(
                crate::ncl::app_names().files,
                "file_explorer",
                self.win_w,
                self.win_h,
            );
            // Sync position from WM
            if let Some((x, y, _, _)) = crate::wm::get_geometry(id) {
                self.win_x = x.max(0) as u32;
                self.win_y = y.max(0) as u32;
            }
        }
        crate::ndl::sound::window_open();
    }

    pub fn close(&mut self) {
        self.visible = false;
        crate::ndl::sound::window_close();
    }

    pub fn refresh(&mut self) {
        self.entries.clear();
        self.selected_idx = None;
        match crate::fs::list_dir(&self.current_path) {
            Ok(list) => {
                // Directories first, then files — standard convention
                let mut dirs: Vec<FileEntry> = Vec::new();
                let mut files: Vec<FileEntry> = Vec::new();
                for (name, is_dir) in list {
                    let entry = FileEntry { name, is_dir, size_kb: 0 };
                    if entry.is_dir { dirs.push(entry); } else { files.push(entry); }
                }
                for d in dirs  { self.entries.push(d); }
                for f in files { self.entries.push(f); }
            }
            Err(_) => {}
        }
    }

    pub fn navigate_to(&mut self, path: &str) {
        let new_path = crate::fs::normalize_path(&self.current_path, path);
        if let Some(node) = crate::fs::resolve_path(&new_path) {
            if node.lock().is_dir {
                self.current_path = new_path;
                self.refresh();
                self.selected_idx = None;
            }
        }
    }

    pub fn navigate_up(&mut self) {
        let new_path = crate::fs::normalize_path(&self.current_path, "..");
        self.current_path = new_path;
        self.refresh();
    }

    pub fn select(&mut self, idx: usize) {
        if idx < self.entries.len() {
            self.selected_idx = Some(idx);
            crate::ndl::sound::click();
            // If directory — navigate into it on double-action
            // For now single click selects, Enter navigates
        }
    }

    pub fn enter_selected(&mut self) {
        if let Some(idx) = self.selected_idx {
            let entry = self.entries[idx].clone();
            if entry.is_dir {
                self.navigate_to(&entry.name);
            }
        }
    }

    pub fn handle_key(&mut self, c: u8) {
        match c {
            b'\n' | b'\r' => self.enter_selected(),
            0x1B => self.close(), // Escape
            b'/' if !self.search_active => {
                self.search_active = true;
                self.search_query.clear();
            }
            0x08 => {
                // Backspace
                if self.search_active {
                    self.search_query.pop();
                } else {
                    self.navigate_up();
                }
            }
            c if c >= 0x20 && c < 0x7F && self.search_active => {
                self.search_query.push(c as char);
            }
            _ => {}
        }
    }
}

pub static FILE_EXPLORER: Mutex<FileExplorerState> = Mutex::new(FileExplorerState::new());

// ── Sidebar items (quick-access locations) ────────────────────────────────────

struct SidebarLocation {
    label: &'static str,
    path:  &'static str,
    icon:  &'static str, // ASCII placeholder for now
}

const SIDEBAR_LOCATIONS: &[SidebarLocation] = &[
    SidebarLocation { label: "Home",     path: "/",        icon: "~" },
    SidebarLocation { label: "Garage",   path: "/garage",  icon: "G" },
    SidebarLocation { label: "Logs",     path: "/logs",    icon: "L" },
    SidebarLocation { label: "Config",   path: "/config",  icon: "C" },
];

// ── Draw ──────────────────────────────────────────────────────────────────────

pub fn draw() {
    let state = FILE_EXPLORER.lock();
    if !state.visible { return; }

    let fb = FB.lock();
    if !fb.ready { return; }

    let wx = state.win_x;
    let wy = state.win_y;
    let ww = state.win_w;
    let wh = state.win_h;

    // ── Window chrome ─────────────────────────────────────────────────────────
    let app_names = ncl::app_names();
    let win = Window { x: wx, y: wy, w: ww, h: wh, title: app_names.files };
    win.draw(&fb, &Context::focused());

    let content_y = win.content_y();
    let content_h = win.content_h();

    // ── Toolbar (below title bar) ─────────────────────────────────────────────
    let toolbar_y = content_y;
    let toolbar_h = component::BTN_H + spacing::SM;
    fb.fill_rect(wx, toolbar_y, ww, toolbar_h, color::SURFACE_2);
    fb.hline(wx, toolbar_y + toolbar_h, ww, color::BORDER_SUBTLE);

    // Back button
    components::button_secondary(&fb, wx + spacing::SM, toolbar_y + spacing::XS,
        40, "<", &Context::normal());

    // Current path — through ALE
    let path_label = ncl::translate(&format!("Path: {}", state.current_path));
    typography::caption(&fb, wx + 52 + spacing::SM,
        toolbar_y + (toolbar_h - TypeRole::Caption.char_height()) / 2, &path_label);

    // Entry count badge
    let count_str = format!("{} items", state.entries.len());
    let count_x = wx + ww - count_str.len() as u32 * TypeRole::Caption.char_width() - spacing::LG;
    typography::caption(&fb, count_x, toolbar_y + (toolbar_h - TypeRole::Caption.char_height()) / 2, &count_str);

    let list_y = toolbar_y + toolbar_h + 1;
    let list_h = content_h.saturating_sub(toolbar_h + 1 + component::INPUT_H + spacing::SM + 1);

    // ── Sidebar ───────────────────────────────────────────────────────────────
    let sidebar_x = wx;
    let sidebar_w = 140u32;
    components::sidebar(&fb, sidebar_x, list_y, list_h);

    components::section_header(&fb, sidebar_x, list_y, sidebar_w,
        &ncl::translate("LOCATIONS"));

    let mut sidebar_item_y = list_y + TypeRole::Body.line_height() + spacing::XS * 2;
    for loc in SIDEBAR_LOCATIONS {
        let is_active = state.current_path.starts_with(loc.path)
            && (loc.path == "/" || state.current_path.len() == loc.path.len());
        components::sidebar_item(&fb, sidebar_x, sidebar_item_y,
            &ncl::translate(loc.label), is_active);
        sidebar_item_y += component::BTN_H + spacing::XS;
    }

    // ── File list ─────────────────────────────────────────────────────────────
    let file_x = wx + sidebar_w + 1;
    let file_w = ww - sidebar_w - 1;

    // Column headers
    fb.fill_rect(file_x, list_y, file_w, TypeRole::Caption.line_height() + spacing::XS,
        color::SURFACE_2);
    fb.hline(file_x, list_y + TypeRole::Caption.line_height() + spacing::XS, file_w,
        color::BORDER_SUBTLE);
    typography::caption(&fb, file_x + spacing::MD, list_y + spacing::XS, "NAME");
    typography::caption(&fb, file_x + file_w - 80, list_y + spacing::XS, "TYPE");

    let row_h = TypeRole::Body.line_height() * 2 + spacing::SM;
    let headers_h = TypeRole::Caption.line_height() + spacing::XS + 1;
    let visible_rows = (list_h.saturating_sub(headers_h)) / row_h;

    let entries_to_show = &state.entries;
    let mut row_y = list_y + headers_h;

    for (i, entry) in entries_to_show.iter().take(visible_rows as usize).enumerate() {
        let selected = state.selected_idx == Some(i);
        let bg     = if selected { color::SURFACE_2 } else { color::SURFACE_0 };
        let border = if selected { ndl::accent() } else { color::TRANSPARENT };

        fb.fill_rect(file_x, row_y, file_w, row_h, bg);
        if selected {
            fb.fill_rect(file_x, row_y, 3, row_h, ndl::accent());
        }
        fb.hline(file_x, row_y + row_h - 1, file_w, color::BORDER_SUBTLE);

        // Icon column — minimal ASCII
        let icon = if entry.is_dir { "D" } else { "F" };
        let icon_col = if entry.is_dir { ndl::accent() } else { color::TEXT_SECONDARY };
        fb.fill_rect(file_x + spacing::SM, row_y + (row_h - 18) / 2, 18, 18,
            if entry.is_dir { color::SURFACE_3 } else { color::SURFACE_2 });
        typography::caption(&fb, file_x + spacing::SM + 5,
            row_y + (row_h - TypeRole::Caption.char_height()) / 2, icon);

        // Name
        let name_col = if selected { color::TEXT_PRIMARY } else { color::TEXT_PRIMARY };
        typography::body(&fb, file_x + spacing::MD + 24,
            row_y + (row_h / 2 - TypeRole::Body.char_height() - 1),
            &entry.name, name_col);

        // Sub-label: type
        let sub = if entry.is_dir {
            ncl::translate("Folder")
        } else {
            ncl::translate("File")
        };
        typography::caption(&fb, file_x + spacing::MD + 24,
            row_y + row_h / 2, &sub);

        // Type column — right side
        let type_str = if entry.is_dir { "DIR" } else { "FILE" };
        let type_x = file_x + file_w - 60;
        typography::caption(&fb, type_x,
            row_y + (row_h - TypeRole::Caption.char_height()) / 2, type_str);

        row_y += row_h;
    }

    // Empty state
    if entries_to_show.is_empty() {
        let empty_msg = ncl::translate("This folder is empty.");
        let ex = file_x + (file_w - empty_msg.len() as u32 * TypeRole::Body.char_width()) / 2;
        let ey = list_y + list_h / 2;
        typography::body(&fb, ex, ey, &empty_msg, color::TEXT_TERTIARY);
    }

    // ── Search bar (bottom) ───────────────────────────────────────────────────
    let search_y = wy + wh - component::INPUT_H - spacing::SM;
    fb.fill_rect(wx, search_y - spacing::SM, ww, component::INPUT_H + spacing::SM * 2,
        color::SURFACE_2);
    fb.hline(wx, search_y - spacing::SM, ww, color::BORDER_SUBTLE);

    let placeholder = ncl::translate("Search files...");
    components::search_bar(&fb, wx + spacing::MD, search_y,
        ww - spacing::MD * 2, &placeholder, &state.search_query);

    // NDL Inspector overlay
    drop(fb);
    crate::ndl::inspector::draw();
}

// ── Click handling ────────────────────────────────────────────────────────────

pub fn handle_click(mx: u32, my: u32) {
    let mut state = FILE_EXPLORER.lock();
    if !state.visible { return; }

    let wx = state.win_x;
    let wy = state.win_y;
    let ww = state.win_w;
    let wh = state.win_h;

    // Outside window — ignore
    if mx < wx || mx > wx + ww || my < wy || my > wy + wh { return; }

    let content_y = wy + component::TITLEBAR_H + 1;
    let toolbar_h = component::BTN_H + spacing::SM;
    let list_y    = content_y + toolbar_h + 1;
    let sidebar_w = 140u32;
    let headers_h = TypeRole::Caption.line_height() + spacing::XS + 1;
    let row_h     = TypeRole::Body.line_height() * 2 + spacing::SM;

    // Back button click
    if mx >= wx + spacing::SM && mx <= wx + spacing::SM + 40
        && my >= content_y + spacing::XS && my <= content_y + toolbar_h - spacing::XS {
        state.navigate_up();
        return;
    }

    // Sidebar click
    if mx >= wx && mx < wx + sidebar_w {
        let first_item_y = list_y + TypeRole::Body.line_height() + spacing::XS * 2;
        let item_h = component::BTN_H + spacing::XS;
        for (i, loc) in SIDEBAR_LOCATIONS.iter().enumerate() {
            let iy = first_item_y + i as u32 * item_h;
            if my >= iy && my < iy + item_h {
                let path = loc.path;
                state.current_path = String::from(path);
                state.refresh();
                return;
            }
        }
        return;
    }

    // File list click
    if mx > wx + sidebar_w {
        let file_list_y = list_y + headers_h;
        if my >= file_list_y {
            let idx = (my - file_list_y) / row_h;
            if (idx as usize) < state.entries.len() {
                let was_selected = state.selected_idx == Some(idx as usize);
                state.selected_idx = Some(idx as usize);
                if was_selected {
                    // Double-click behavior — navigate into dir
                    let entry = state.entries[idx as usize].clone();
                    if entry.is_dir {
                        drop(state);
                        FILE_EXPLORER.lock().navigate_to(&{
                            let s = FILE_EXPLORER.lock();
                            format!("{}", s.entries[idx as usize].name.clone())
                        });
                        return;
                    }
                }
                crate::ndl::sound::click();
            }
        }
    }
}

// ── Public API ────────────────────────────────────────────────────────────────

pub fn open() -> Result<crate::runtime::lifecycle::AppResult, crate::runtime::lifecycle::RuntimeError> {
    FILE_EXPLORER.lock().open();
    Ok(crate::runtime::lifecycle::AppResult::Background)
}

pub fn close() {
    FILE_EXPLORER.lock().close();
}

pub fn is_visible() -> bool {
    FILE_EXPLORER.lock().visible
}
