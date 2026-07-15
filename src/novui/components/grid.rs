use alloc::vec::Vec;
use crate::novui::view::{View, ViewKind};
use super::strategy::{LayoutStrategy, LayoutState, LayoutTransition};

pub struct GridStrategy {
    columns: u32,
    min_width: u32,
    max_width: u32,
    gap: u32,
    children: Vec<(u32, u32, View)>, // span, row_span, view
    state: LayoutState,
    transition: LayoutTransition,
}

impl GridStrategy {
    pub fn new() -> Self {
        Self {
            columns: 12,
            min_width: 0,
            max_width: 9999,
            gap: 16,
            children: Vec::new(),
            state: LayoutState::Normal,
            transition: LayoutTransition::Instant,
        }
    }

    pub fn columns(mut self, count: u32) -> Self {
        self.columns = count;
        self
    }

    pub fn min_column_width(mut self, px: u32) -> Self {
        self.min_width = px;
        self
    }

    pub fn max_column_width(mut self, px: u32) -> Self {
        self.max_width = px;
        self
    }

    pub fn gap(mut self, spacing: u32) -> Self {
        self.gap = spacing;
        self
    }

    pub fn add(self, view: View) -> GridChildBuilder {
        GridChildBuilder {
            parent: self,
            span: 1,
            row_span: 1,
            view,
        }
    }
    
    // Internal helper for the child builder
    fn commit_child(mut self, span: u32, row_span: u32, view: View) -> Self {
        self.children.push((span, row_span, view));
        self
    }
}

pub struct GridChildBuilder {
    parent: GridStrategy,
    span: u32,
    row_span: u32,
    view: View,
}

impl GridChildBuilder {
    pub fn span(mut self, columns: u32) -> Self {
        self.span = columns;
        self
    }

    pub fn row_span(mut self, rows: u32) -> Self {
        self.row_span = rows;
        self
    }

    pub fn commit(self) -> GridStrategy {
        self.parent.commit_child(self.span, self.row_span, self.view)
    }
}

impl LayoutStrategy for GridStrategy {
    fn state(mut self, state: LayoutState) -> Self {
        self.state = state;
        self
    }

    fn transition(mut self, transition: LayoutTransition) -> Self {
        self.transition = transition;
        self
    }

    fn build(self) -> View {
        // Grid logic is complex, for now we map to a column of rows
        // A true grid widget will be needed in the renderer later
        let mut main_col = View::column().spacing(self.gap);
        for (_, _, child) in self.children {
            main_col = main_col.child(child);
        }
        main_col
    }
}
