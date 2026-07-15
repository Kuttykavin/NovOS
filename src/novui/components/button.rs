use alloc::string::String;
use crate::novui::view::{View, ViewKind};
use crate::novui::widget::{Widget, WidgetKind};
use crate::novui::app::WidgetId;

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Outline,
    Ghost,
    Destructive,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonSize {
    Small,
    Medium,
    Large,
}

pub struct Button;

impl Button {
    pub fn new() -> ButtonBuilder {
        ButtonBuilder {
            variant: ButtonVariant::Primary,
            size: ButtonSize::Medium,
            label: String::new(),
            is_disabled: false,
            is_loading: false,
            id: 0,
        }
    }
}

pub struct ButtonBuilder {
    variant: ButtonVariant,
    size: ButtonSize,
    label: String,
    is_disabled: bool,
    is_loading: bool,
    id: u32,
}

impl ButtonBuilder {
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn label(mut self, text: &str) -> Self {
        self.label = String::from(text);
        self
    }

    pub fn disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn loading(mut self, is_loading: bool) -> Self {
        self.is_loading = is_loading;
        self
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }

    pub fn build(self) -> View {
        // Map the Builder configuration back to a View tree
        let mut v = View {
            kind: ViewKind::Widget,
            children: alloc::vec::Vec::new(),
            layout: crate::novui::layout::LayoutSpec::default(),
            widget: Some(Widget {
                kind: WidgetKind::Button {
                    label: self.label,
                    primary: self.variant == ButtonVariant::Primary,
                },
                id: if self.id == 0 { WidgetId::NONE } else { WidgetId(self.id) },
                state: crate::novui::state::WidgetState::Idle,
            }),
            id: self.id,
        };

        // For now, map variant/size to existing layouts where possible
        // (In M15.5 we will update the renderer to draw these explicitly)
        v
    }
}
