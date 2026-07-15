use crate::novui::view::{View, ViewKind};
use crate::ndl::{radius, color};

pub struct Panel;

impl Panel {
    pub fn new() -> PanelBuilder {
        PanelBuilder {
            bg_color: color::SURFACE_1,
            border_color: color::TRANSPARENT,
            radius: radius::SM,
            elevation: 1,
            child: None,
        }
    }
}

pub struct PanelBuilder {
    bg_color: u32,
    border_color: u32,
    radius: u32,
    elevation: u32,
    child: Option<View>,
}

impl PanelBuilder {
    pub fn background(mut self, color: u32) -> Self {
        self.bg_color = color;
        self
    }

    pub fn border(mut self, color: u32) -> Self {
        self.border_color = color;
        self
    }

    pub fn radius(mut self, radius: u32) -> Self {
        self.radius = radius;
        self
    }

    pub fn elevation(mut self, level: u32) -> Self {
        self.elevation = level;
        self
    }

    pub fn child(mut self, view: View) -> Self {
        self.child = Some(view);
        self
    }

    pub fn build(self) -> View {
        // A Panel could just be a Padded view with a special background widget
        // For now, map it to a padded container
        if let Some(child) = self.child {
            View::padded(16, child).color(self.bg_color)
        } else {
            View::spacer()
        }
    }
}
