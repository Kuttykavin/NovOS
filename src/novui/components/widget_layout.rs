use alloc::vec::Vec;
use crate::novui::view::{View, ViewKind};
use super::strategy::{LayoutStrategy, LayoutState, LayoutTransition};

#[derive(Clone, Copy, PartialEq)]
pub enum WidgetSize {
    S1x1,
    S2x1,
    S2x2,
    S4x2,
}

pub struct WidgetStrategy {
    widgets: Vec<(View, WidgetSize, bool)>, // view, size, is_locked
    allow_reorder: bool,
    grid_snapping: bool,
    state: LayoutState,
    transition: LayoutTransition,
}

impl WidgetStrategy {
    pub fn new() -> Self {
        Self {
            widgets: Vec::new(),
            allow_reorder: true,
            grid_snapping: true,
            state: LayoutState::Normal,
            transition: LayoutTransition::Instant,
        }
    }

    pub fn add_widget(mut self, view: View, size: WidgetSize) -> Self {
        self.widgets.push((view, size, false));
        self
    }

    pub fn lock_widget(mut self, id: u32) -> Self {
        // In a real implementation we would scan self.widgets to find the view by id and lock it
        self
    }

    pub fn allow_reorder(mut self, allow: bool) -> Self {
        self.allow_reorder = allow;
        self
    }

    pub fn grid_snapping(mut self, snap: bool) -> Self {
        self.grid_snapping = snap;
        self
    }
}

impl LayoutStrategy for WidgetStrategy {
    fn state(mut self, state: LayoutState) -> Self {
        self.state = state;
        self
    }

    fn transition(mut self, transition: LayoutTransition) -> Self {
        self.transition = transition;
        self
    }

    fn build(self) -> View {
        let mut row = View::row().spacing(16).padding(16).fill_w();
        for (w, _, _) in self.widgets {
            row = row.child(w);
        }
        row
    }
}
