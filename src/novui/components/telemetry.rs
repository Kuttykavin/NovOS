use alloc::string::String;
use crate::novui::view::{View, ViewKind};

#[derive(Clone, Copy, PartialEq)]
pub enum GraphType {
    Sparkline,
    LiveScroll,
    Historical,
}

pub struct TelemetryGraphBuilder {
    graph_type: GraphType,
    data_source: String,
    line_color: u32,
    fill_opacity: f32,
    show_axes: bool,
    auto_scale: bool,
    y_bounds: Option<(f64, f64)>,
}

impl TelemetryGraphBuilder {
    pub fn new() -> Self {
        Self {
            graph_type: GraphType::Sparkline,
            data_source: String::new(),
            line_color: crate::ndl::accent(),
            fill_opacity: 0.2,
            show_axes: false,
            auto_scale: true,
            y_bounds: None,
        }
    }

    pub fn graph_type(mut self, t: GraphType) -> Self {
        self.graph_type = t;
        self
    }

    pub fn data_source(mut self, stream_id: &str) -> Self {
        self.data_source = String::from(stream_id);
        self
    }

    pub fn line_color(mut self, color: u32) -> Self {
        self.line_color = color;
        self
    }

    pub fn fill_opacity(mut self, opacity: f32) -> Self {
        self.fill_opacity = opacity;
        self
    }

    pub fn show_axes(mut self, show: bool) -> Self {
        self.show_axes = show;
        self
    }

    pub fn auto_scale(mut self, auto: bool) -> Self {
        self.auto_scale = auto;
        self
    }

    pub fn y_bounds(mut self, min: f64, max: f64) -> Self {
        self.y_bounds = Some((min, max));
        self
    }

    pub fn build(self) -> View {
        // Since we don't have a Graph Widget yet, we represent it as a padded
        // container holding a placeholder string to satisfy the layout engine.
        View::padded(8, View::text(&alloc::format!("Graph[{}]", self.data_source)))
            .color(crate::ndl::color::SURFACE_2)
            .fill_w()
    }
}
