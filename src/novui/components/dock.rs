use crate::novui::view::{View, ViewKind};
use super::strategy::{LayoutStrategy, LayoutState, LayoutTransition};

pub enum DockPosition { Bottom, Left }

// A placeholder for the system application registry we'll integrate with later
pub struct ApplicationRegistry;

pub struct DockStrategy {
    position: DockPosition,
    auto_hide: bool,
    state: LayoutState,
    transition: LayoutTransition,
}

impl DockStrategy {
    pub fn new() -> Self {
        Self {
            position: DockPosition::Bottom,
            auto_hide: false,
            state: LayoutState::Normal,
            transition: LayoutTransition::Instant,
        }
    }

    pub fn position(mut self, pos: DockPosition) -> Self {
        self.position = pos;
        self
    }

    pub fn auto_hide(mut self, hide: bool) -> Self {
        self.auto_hide = hide;
        self
    }

    pub fn bind(mut self, registry: &ApplicationRegistry) -> Self {
        // Will reactively bind to registry in future
        self
    }
}

impl LayoutStrategy for DockStrategy {
    fn state(mut self, state: LayoutState) -> Self {
        self.state = state;
        self
    }

    fn transition(mut self, transition: LayoutTransition) -> Self {
        self.transition = transition;
        self
    }

    fn build(self) -> View {
        // Temporary placeholder rendering
        View::padded(8, View::text("Dock [Data Bound]"))
            .color(crate::ndl::color::SURFACE_2)
    }
}
