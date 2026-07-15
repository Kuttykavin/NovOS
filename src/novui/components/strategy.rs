use crate::novui::view::View;

#[derive(Clone, Copy, PartialEq)]
pub enum LayoutState {
    Loading,
    Empty,
    Offline,
    Error,
    Compact,
    Expanded,
    Normal,
}

#[derive(Clone, Copy, PartialEq)]
pub enum LayoutTransition {
    Smooth,
    Spring,
    Fade,
    Slide,
    Instant,
}

pub trait LayoutStrategy {
    fn state(self, state: LayoutState) -> Self;
    fn transition(self, transition: LayoutTransition) -> Self;
    fn build(self) -> View;
}
