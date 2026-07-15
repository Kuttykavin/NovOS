//! NovUI — Widget Definitions
//!
//! Widgets describe BEHAVIOR, not drawing.
//! The renderer reads widget kind + state and paints accordingly.
//!
//! "Everything is a Surface." — NovUI philosophy
//!
//! A widget holds:
//!   - What it is (kind)
//!   - What data it displays
//!   - Its interactive ID (for event routing)
//!   - Its current state (driven by WidgetStateTable)

use alloc::string::String;
use alloc::vec::Vec;
use alloc::boxed::Box;
use crate::novui::view::View;
use crate::novui::app::WidgetId;
use crate::novui::state::WidgetState;

// ── Widget ────────────────────────────────────────────────────────────────────

pub struct Widget {
    pub kind:  WidgetKind,
    pub id:    WidgetId,
    pub state: WidgetState,
}

impl Widget {
    fn leaf(kind: WidgetKind) -> Self {
        Widget { kind, id: WidgetId::NONE, state: WidgetState::Idle }
    }

    fn interactive(kind: WidgetKind, id: u32) -> Self {
        Widget { kind, id: WidgetId(id), state: WidgetState::Idle }
    }

    // ── Constructors ──────────────────────────────────────────────────────────

    pub fn button(label: &str, id: u32) -> Self {
        Self::interactive(WidgetKind::Button {
            label: String::from(label), primary: true,
        }, id)
    }

    pub fn button_secondary(label: &str, id: u32) -> Self {
        Self::interactive(WidgetKind::Button {
            label: String::from(label), primary: false,
        }, id)
    }

    pub fn text(content: &str) -> Self {
        Self::leaf(WidgetKind::Text {
            content: String::from(content),
            role:    TextRole::Body,
            color:   None,
        })
    }

    pub fn heading(content: &str) -> Self {
        Self::leaf(WidgetKind::Text {
            content: String::from(content),
            role:    TextRole::Heading,
            color:   None,
        })
    }

    pub fn caption(content: &str) -> Self {
        Self::leaf(WidgetKind::Text {
            content: String::from(content),
            role:    TextRole::Caption,
            color:   None,
        })
    }

    pub fn card(title: &str, subtitle: &str, selected: bool) -> Self {
        Self::leaf(WidgetKind::Card {
            title:    String::from(title),
            subtitle: String::from(subtitle),
            selected,
        })
    }

    pub fn nav_item(label: &str, active: bool, id: u32) -> Self {
        Self::interactive(WidgetKind::NavItem {
            label: String::from(label), active,
        }, id)
    }

    pub fn toggle(label: &str, on: bool, id: u32) -> Self {
        Self::interactive(WidgetKind::Toggle {
            label: String::from(label), on,
        }, id)
    }

    pub fn input(placeholder: &str, value: &str, id: u32) -> Self {
        Self::interactive(WidgetKind::Input {
            placeholder: String::from(placeholder),
            value:       String::from(value),
        }, id)
    }

    pub fn progress(pct: u32, danger_at: u32) -> Self {
        Self::leaf(WidgetKind::Progress { pct, danger_at })
    }

    pub fn separator() -> Self {
        Self::leaf(WidgetKind::Separator)
    }

    pub fn spacer() -> Self {
        Self::leaf(WidgetKind::Spacer)
    }

    pub fn section_header(title: &str) -> Self {
        Self::leaf(WidgetKind::SectionHeader {
            title: String::from(title),
        })
    }

    pub fn status(label: &str, ok: bool) -> Self {
        Self::leaf(WidgetKind::Status {
            label: String::from(label), ok,
        })
    }

    pub fn label(key: &str, value: &str) -> Self {
        Self::leaf(WidgetKind::Label {
            key:   String::from(key),
            value: String::from(value),
        })
    }

    pub fn list_view(items: Vec<String>, selected: Vec<String>) -> Self {
        Self::leaf(WidgetKind::ListView { items, selected })
    }

    pub fn grid_view(items: Vec<String>, selected: Vec<String>) -> Self {
        Self::leaf(WidgetKind::GridView { items, selected })
    }

    pub fn tree_view(items: Vec<String>, expanded: Vec<String>) -> Self {
        Self::leaf(WidgetKind::TreeView { items, expanded })
    }

    pub fn breadcrumb(path: &str) -> Self {
        Self::leaf(WidgetKind::Breadcrumb { path: String::from(path) })
    }

    pub fn toolbar(actions: Vec<String>) -> Self {
        Self::leaf(WidgetKind::Toolbar { actions })
    }

    pub fn context_menu(actions: Vec<String>) -> Self {
        Self::leaf(WidgetKind::ContextMenu { actions })
    }

    pub fn split_view(left_pct: u32) -> Self {
        Self::leaf(WidgetKind::SplitView { left_pct })
    }
}

// ── Widget Kinds ──────────────────────────────────────────────────────────────

pub enum WidgetKind {
    // Interactive
    Button        { label: String, primary: bool },
    NavItem       { label: String, active: bool },
    Toggle        { label: String, on: bool },
    Input         { placeholder: String, value: String },

    // Advanced Interactive
    ListView      { items: Vec<String>, selected: Vec<String> },
    GridView      { items: Vec<String>, selected: Vec<String> },
    TreeView      { items: Vec<String>, expanded: Vec<String> },
    Breadcrumb    { path: String },
    Toolbar       { actions: Vec<String> },
    ContextMenu   { actions: Vec<String> },
    SplitView     { left_pct: u32 },

    // Display
    Text          { content: String, role: TextRole, color: Option<u32> },
    Card          { title: String, subtitle: String, selected: bool },
    Progress      { pct: u32, danger_at: u32 },
    Status        { label: String, ok: bool },
    Label         { key: String, value: String },
    SectionHeader { title: String },
    Separator,
    Spacer,
}

// ── Text Role ─────────────────────────────────────────────────────────────────
// Maps to NDL typography type roles

#[derive(Clone, Copy, PartialEq)]
pub enum TextRole {
    DisplayXL,
    DisplayL,
    Heading,
    Subheading,
    Body,
    Caption,
    Mono,
}

impl TextRole {
    pub fn to_ndl(&self) -> crate::ndl::typography::TypeRole {
        use crate::ndl::typography::TypeRole;
        match self {
            TextRole::DisplayXL  => TypeRole::DisplayXL,
            TextRole::DisplayL   => TypeRole::DisplayL,
            TextRole::Heading    => TypeRole::Heading,
            TextRole::Subheading => TypeRole::Subheading,
            TextRole::Body       => TypeRole::Body,
            TextRole::Caption    => TypeRole::Caption,
            TextRole::Mono       => TypeRole::Mono,
        }
    }

    pub fn default_color(&self) -> u32 {
        use crate::ndl::color;
        match self {
            TextRole::DisplayXL | TextRole::DisplayL => crate::ndl::accent(),
            TextRole::Heading   => color::TEXT_PRIMARY,
            TextRole::Subheading => color::TEXT_PRIMARY,
            TextRole::Body      => color::TEXT_PRIMARY,
            TextRole::Caption   => color::TEXT_SECONDARY,
            TextRole::Mono      => color::TEXT_SECONDARY,
        }
    }
}
