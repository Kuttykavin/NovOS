use alloc::vec::Vec;
use crate::novui::view::{View, ViewKind};
use super::strategy::{LayoutStrategy, LayoutState, LayoutTransition};

pub struct SplitStrategy {
    is_vertical: bool,
    initial_pct: u32,
    min_pct: u32,
    resizable: bool,
    children: Vec<View>,
    state: LayoutState,
    transition: LayoutTransition,
}

impl SplitStrategy {
    pub fn vertical() -> Self {
        Self {
            is_vertical: true,
            initial_pct: 50,
            min_pct: 10,
            resizable: true,
            children: Vec::new(),
            state: LayoutState::Normal,
            transition: LayoutTransition::Instant,
        }
    }

    pub fn horizontal() -> Self {
        Self {
            is_vertical: false,
            initial_pct: 50,
            min_pct: 10,
            resizable: true,
            children: Vec::new(),
            state: LayoutState::Normal,
            transition: LayoutTransition::Instant,
        }
    }

    pub fn initial_split_percent(mut self, pct: u32) -> Self {
        self.initial_pct = pct;
        self
    }

    pub fn min_split_percent(mut self, pct: u32) -> Self {
        self.min_pct = pct;
        self
    }

    pub fn resizable(mut self, is_resizable: bool) -> Self {
        self.resizable = is_resizable;
        self
    }

    pub fn child(mut self, view: View) -> Self {
        self.children.push(view);
        self
    }
}

impl LayoutStrategy for SplitStrategy {
    fn state(mut self, state: LayoutState) -> Self {
        self.state = state;
        self
    }

    fn transition(mut self, transition: LayoutTransition) -> Self {
        self.transition = transition;
        self
    }

    fn build(self) -> View {
        if self.children.len() == 2 && !self.is_vertical {
            // Map to the existing split_view widget for 2 horizontal children
            let mut sv = View::split_view(self.initial_pct, 0);
            sv = sv.children(self.children);
            sv.layout.fill_width = true;
            sv.layout.fill_height = true;
            sv
        } else {
            // Fallback for nested/vertical/multi-child
            let mut container = if self.is_vertical { View::column() } else { View::row() };
            for mut c in self.children {
                c.layout.fill_width = true;
                c.layout.fill_height = true;
                container = container.child(c);
            }
            container
        }
    }
}
