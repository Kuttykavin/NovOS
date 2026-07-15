use alloc::vec::Vec;
use crate::novui::view::{View, ViewKind};
use super::strategy::{LayoutStrategy, LayoutState, LayoutTransition};

#[derive(Clone, Copy, PartialEq)]
pub enum DashboardMode {
    Track,
    Cruise,
    Standard,
}

pub enum DashboardZone {
    Primary,
    Secondary,
    Telemetry,
    Media,
    Climate,
    Custom(&'static str),
}

pub struct DashboardStrategy {
    zones: Vec<(DashboardZone, View)>,
    mode: DashboardMode,
    state: LayoutState,
    transition: LayoutTransition,
}

impl DashboardStrategy {
    pub fn new() -> Self {
        Self {
            zones: Vec::new(),
            mode: DashboardMode::Standard,
            state: LayoutState::Normal,
            transition: LayoutTransition::Instant,
        }
    }

    pub fn add_zone(mut self, zone: DashboardZone, view: View) -> Self {
        self.zones.push((zone, view));
        self
    }

    pub fn mode(mut self, mode: DashboardMode) -> Self {
        self.mode = mode;
        self
    }
}

impl LayoutStrategy for DashboardStrategy {
    fn state(mut self, state: LayoutState) -> Self {
        self.state = state;
        self
    }

    fn transition(mut self, transition: LayoutTransition) -> Self {
        self.transition = transition;
        self
    }

    fn build(self) -> View {
        // Compose generic zones into a standard View tree layout
        let mut col = View::column().fill_h().fill_w();
        for (_, view) in self.zones {
            col = col.child(view);
        }
        col
    }
}
