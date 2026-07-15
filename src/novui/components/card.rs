use alloc::string::String;
use alloc::vec::Vec;
use crate::novui::view::{View, ViewKind};
use crate::novui::widget::{Widget, WidgetKind};

#[derive(Clone, Copy, PartialEq)]
pub enum CardStyle {
    Elevated,
    Outlined,
    Filled,
}

pub struct Card;

impl Card {
    pub fn new() -> CardBuilder {
        CardBuilder {
            style: CardStyle::Elevated,
            title: String::new(),
            subtitle: String::new(),
            content: None,
            actions: Vec::new(),
            interactive: false,
        }
    }
}

pub struct CardBuilder {
    style: CardStyle,
    title: String,
    subtitle: String,
    content: Option<View>,
    actions: Vec<View>,
    interactive: bool,
}

impl CardBuilder {
    pub fn style(mut self, style: CardStyle) -> Self {
        self.style = style;
        self
    }

    pub fn title(mut self, text: &str) -> Self {
        self.title = String::from(text);
        self
    }

    pub fn subtitle(mut self, text: &str) -> Self {
        self.subtitle = String::from(text);
        self
    }

    pub fn content(mut self, view: View) -> Self {
        self.content = Some(view);
        self
    }

    pub fn actions(mut self, views: Vec<View>) -> Self {
        self.actions = views;
        self
    }

    pub fn interactive(mut self, is_interactive: bool) -> Self {
        self.interactive = is_interactive;
        self
    }

    pub fn build(self) -> View {
        let mut column = View::column().padding(16).fill_w();

        // Standard card widget for the top part (title/subtitle)
        let mut header = View {
            kind: ViewKind::Widget,
            children: Vec::new(),
            layout: crate::novui::layout::LayoutSpec::default(),
            widget: Some(Widget {
                kind: WidgetKind::Card {
                    title: self.title,
                    subtitle: self.subtitle,
                    selected: false,
                },
                id: crate::novui::app::WidgetId::NONE,
                state: crate::novui::state::WidgetState::Idle,
            }),
            id: 0,
        };
        header.layout.fill_width = true;
        column = column.child(header);

        if let Some(content) = self.content {
            column = column.child(View::padded(8, content));
        }

        if !self.actions.is_empty() {
            let mut action_row = View::row().spacing(8);
            for action in self.actions {
                action_row = action_row.child(action);
            }
            column = column.child(action_row);
        }

        column
    }
}
