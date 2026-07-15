//! NovUI Focus Manager (RFC-0006)
//!
//! Owns keyboard focus within a single window.
//! The WM owns which window is focused.
//! The FocusManager owns which widget within that window is focused.
//!
//! Widgets never manage their own focus.
//! Focus is a runtime concern owned by AppRunner.

use alloc::vec::Vec;

pub struct FocusManager {
    /// Ordered list of focusable widget IDs (depth-first tree order)
    focusable: Vec<u32>,
    /// Current index into focusable list
    focused:   Option<usize>,
}

impl FocusManager {
    pub const fn new() -> Self {
        FocusManager { focusable: Vec::new(), focused: None }
    }

    /// Called after each layout pass — discovers all focusable widgets
    pub fn set_focusable(&mut self, ids: Vec<u32>) {
        let prev_id = self.focused_id();
        self.focusable = ids;
        // Restore focus to same widget ID if still present
        if let Some(prev) = prev_id {
            self.focused = self.focusable.iter().position(|&id| id == prev);
        }
        // If no focus and widgets exist, focus first
        if self.focused.is_none() && !self.focusable.is_empty() {
            self.focused = Some(0);
        }
    }

    /// Tab — advance focus to next widget
    pub fn focus_next(&mut self) {
        if self.focusable.is_empty() { return; }
        self.focused = Some(match self.focused {
            None    => 0,
            Some(i) => (i + 1) % self.focusable.len(),
        });
    }

    /// Shift+Tab — move focus to previous widget
    pub fn focus_prev(&mut self) {
        if self.focusable.is_empty() { return; }
        self.focused = Some(match self.focused {
            None    => self.focusable.len().saturating_sub(1),
            Some(0) => self.focusable.len().saturating_sub(1),
            Some(i) => i - 1,
        });
    }

    /// Focus a specific widget by ID
    pub fn focus_widget(&mut self, id: u32) {
        self.focused = self.focusable.iter().position(|&w| w == id);
    }

    /// Clear focus — no widget focused
    pub fn clear(&mut self) {
        self.focused = None;
    }

    /// Get the currently focused widget ID
    pub fn focused_id(&self) -> Option<u32> {
        self.focused.and_then(|i| self.focusable.get(i).copied())
    }

    pub fn is_focused(&self, id: u32) -> bool {
        self.focused_id() == Some(id)
    }
}

// ── Focus discovery ────────────────────────────────────────────────────────
// Walks a LayoutNode tree and collects all focusable widget IDs.

pub fn collect_focusable(node: &crate::novui::layout::LayoutNode) -> Vec<u32> {
    let mut ids = Vec::new();
    collect_recursive(node, &mut ids);
    ids
}

fn collect_recursive(node: &crate::novui::layout::LayoutNode, ids: &mut Vec<u32>) {
    // A node is focusable if it has a non-zero widget_id
    if node.widget_id != 0 {
        ids.push(node.widget_id);
    }
    for child in &node.children {
        collect_recursive(child, ids);
    }
}
