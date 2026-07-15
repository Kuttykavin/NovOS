//! NovUI — State Management
//!
//! Every widget has a state. State drives rendering.
//! State changes trigger rebuild. No manual redraws.
//!
//! Widget states:
//!   Idle → Hover → Pressed → Focused → Disabled → Selected
//!
//! App state: a simple key-value store that persists across frames.
//! When app state changes, the runner marks dirty and rebuilds.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

// ── Widget State ──────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum WidgetState {
    Idle,
    Hovered,
    Pressed,
    Focused,
    Disabled,
    Selected,
    Error,
}

impl WidgetState {
    pub fn is_interactive(&self) -> bool {
        !matches!(self, WidgetState::Disabled)
    }
}

// ── App State ─────────────────────────────────────────────────────────────────

pub struct AppState {
    // String values (for text inputs, labels)
    strings: BTreeMap<String, String>,
    // Numeric values (for sliders, counters, indices)
    numbers: BTreeMap<String, i64>,
    // Boolean flags (for toggles, checkboxes)
    flags:   BTreeMap<String, bool>,
    // Dirty flag — set when any state changes
    pub dirty: bool,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            strings: BTreeMap::new(),
            numbers: BTreeMap::new(),
            flags:   BTreeMap::new(),
            dirty:   false,
        }
    }

    /// Const version for static initialization
    pub const fn new_const() -> Self {
        AppState {
            strings: BTreeMap::new(),
            numbers: BTreeMap::new(),
            flags:   BTreeMap::new(),
            dirty:   false,
        }
    }

    // ── String state ─────────────────────────────────────────────────────────

    pub fn set_str(&mut self, key: &str, val: &str) {
        let changed = self.strings.get(key).map(|v| v != val).unwrap_or(true);
        if changed {
            self.strings.insert(String::from(key), String::from(val));
            self.dirty = true;
        }
    }

    pub fn get_str<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.strings.get(key).map(|s| s.as_str()).unwrap_or(default)
    }

    // ── Numeric state ─────────────────────────────────────────────────────────

    pub fn set_num(&mut self, key: &str, val: i64) {
        let changed = self.numbers.get(key).map(|v| *v != val).unwrap_or(true);
        if changed {
            self.numbers.insert(String::from(key), val);
            self.dirty = true;
        }
    }

    pub fn get_num(&self, key: &str, default: i64) -> i64 {
        *self.numbers.get(key).unwrap_or(&default)
    }

    pub fn increment(&mut self, key: &str) {
        let cur = self.get_num(key, 0);
        self.set_num(key, cur + 1);
    }

    // ── Boolean state ─────────────────────────────────────────────────────────

    pub fn set_flag(&mut self, key: &str, val: bool) {
        let changed = self.flags.get(key).map(|v| *v != val).unwrap_or(true);
        if changed {
            self.flags.insert(String::from(key), val);
            self.dirty = true;
        }
    }

    pub fn get_flag(&self, key: &str, default: bool) -> bool {
        *self.flags.get(key).unwrap_or(&default)
    }

    pub fn toggle(&mut self, key: &str) {
        let cur = self.get_flag(key, false);
        self.set_flag(key, !cur);
    }

    // ── Reset ─────────────────────────────────────────────────────────────────

    pub fn clear_dirty(&mut self) {
        self.dirty = false;
    }
}

// ── Widget State Table ────────────────────────────────────────────────────────
// Tracks the interactive state of every widget in the current view tree.

pub struct WidgetStateTable {
    states:  BTreeMap<u32, WidgetState>, // widget_id → state
    focused: Option<u32>,
    hovered: Option<u32>,
}

impl WidgetStateTable {
    pub fn new() -> Self {
        WidgetStateTable {
            states:  BTreeMap::new(),
            focused: None,
            hovered: None,
        }
    }

    pub fn get(&self, id: u32) -> WidgetState {
        *self.states.get(&id).unwrap_or(&WidgetState::Idle)
    }

    pub fn set(&mut self, id: u32, state: WidgetState) {
        self.states.insert(id, state);
    }

    pub fn set_hovered(&mut self, id: Option<u32>) {
        if let Some(old) = self.hovered {
            if self.get(old) == WidgetState::Hovered {
                self.states.insert(old, WidgetState::Idle);
            }
        }
        self.hovered = id;
        if let Some(new_id) = id {
            if self.get(new_id) == WidgetState::Idle {
                self.states.insert(new_id, WidgetState::Hovered);
            }
        }
    }

    pub fn set_focused(&mut self, id: Option<u32>) {
        if let Some(old) = self.focused {
            if self.get(old) == WidgetState::Focused {
                self.states.insert(old, WidgetState::Idle);
            }
        }
        self.focused = id;
        if let Some(new_id) = id {
            self.states.insert(new_id, WidgetState::Focused);
        }
    }

    pub fn press(&mut self, id: u32) {
        self.states.insert(id, WidgetState::Pressed);
    }

    pub fn release(&mut self, id: u32) {
        self.states.insert(id, WidgetState::Idle);
    }

    pub fn focused_id(&self) -> Option<u32> { self.focused }
}

// ── Selection State ────────────────────────────────────────────────────────

#[derive(Clone, Default)]
pub struct SelectionModel {
    pub selected_ids: Vec<String>,
    pub multi_select: bool,
}

impl SelectionModel {
    pub fn new(multi_select: bool) -> Self {
        SelectionModel {
            selected_ids: Vec::new(),
            multi_select,
        }
    }

    pub fn select(&mut self, id: &str) {
        if !self.multi_select {
            self.selected_ids.clear();
        }
        if !self.selected_ids.iter().any(|i| i == id) {
            self.selected_ids.push(String::from(id));
        }
    }

    pub fn deselect(&mut self, id: &str) {
        self.selected_ids.retain(|i| i != id);
    }

    pub fn toggle(&mut self, id: &str) {
        if self.is_selected(id) {
            self.deselect(id);
        } else {
            self.select(id);
        }
    }

    pub fn is_selected(&self, id: &str) -> bool {
        self.selected_ids.iter().any(|i| i == id)
    }

    pub fn clear(&mut self) {
        self.selected_ids.clear();
    }
}

// ── Scroll State ──────────────────────────────────────────────────────────

#[derive(Clone, Copy, Default)]
pub struct ScrollState {
    pub offset_x: i32,
    pub offset_y: i32,
    pub content_h: u32,
    pub view_h: u32,
}

impl ScrollState {
    pub fn scroll(&mut self, dy: i32) {
        let max_scroll = (self.content_h as i32 - self.view_h as i32).max(0);
        self.offset_y = (self.offset_y + dy).max(0).min(max_scroll);
    }
}

