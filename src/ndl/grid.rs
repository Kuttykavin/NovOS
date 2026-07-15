//! NDL Layout Engine & Grid Math
//!
//! Provides the mathematical boundaries for 4/8/12 column layouts.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GridType {
    Columns4,
    Columns8,
    Columns12,
}

pub struct GridConfig {
    pub columns: u32,
    pub gutter: u32,
    pub margin: u32,
    pub max_width: u32,
}

impl GridConfig {
    pub fn for_width(screen_width: u32) -> Self {
        if screen_width <= 600 {
            Self { columns: 4, gutter: 16, margin: 12, max_width: 600 }
        } else if screen_width <= 1024 {
            Self { columns: 8, gutter: 16, margin: 24, max_width: 1024 }
        } else {
            Self { columns: 12, gutter: 24, margin: 32, max_width: 2560 }
        }
    }

    /// Calculates the starting X position and the total width of an element spanning `span` columns,
    /// starting at `start_col` (0-indexed).
    pub fn calculate_span(&self, screen_width: u32, start_col: u32, span: u32) -> (u32, u32) {
        let span = span.min(self.columns - start_col);
        if span == 0 { return (0, 0); }

        let active_width = screen_width.saturating_sub(self.margin * 2);
        let total_gutters = self.columns - 1;
        let total_gutter_space = total_gutters * self.gutter;
        
        let col_width = active_width.saturating_sub(total_gutter_space) / self.columns;

        let start_x = self.margin + (start_col * (col_width + self.gutter));
        let width = (span * col_width) + ((span - 1) * self.gutter);

        (start_x, width)
    }
}
