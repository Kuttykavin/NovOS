//! NovUI — View Tree
//!
//! A View is a node in the UI tree. It is NOT a widget (no drawing here).
//! It describes structure and intent. The renderer paints it.
//!
//! "Everything is a Surface." — NovUI philosophy
//!
//! Tree example:
//!
//!   View::window("Garage")
//!     .child(View::row()
//!       .child(View::sidebar()
//!         .child(View::nav_item("My Cars", true))
//!         .child(View::nav_item("Service", false)))
//!       .child(View::column()
//!         .child(View::heading("My Vehicles"))
//!         .child(View::card("R34", "Stage 2 Build", true))
//!         .child(View::card("Supra MK4", "Stock", false))))

use alloc::vec::Vec;
use alloc::string::String;
use crate::novui::widget::{Widget, WidgetKind};
use crate::novui::layout::LayoutSpec;

// ── View Node ─────────────────────────────────────────────────────────────────

pub struct View {
    /// What this view is
    pub kind:     ViewKind,
    /// Child views
    pub children: Vec<View>,
    /// Layout specification
    pub layout:   LayoutSpec,
    /// Optional widget (leaf nodes only)
    pub widget:   Option<Widget>,
    /// Unique ID within the tree (set by layout engine)
    pub id:       u32,
}

impl View {
    fn new(kind: ViewKind) -> Self {
        View {
            kind,
            children: Vec::new(),
            layout:   LayoutSpec::default(),
            widget:   None,
            id:       0,
        }
    }

    // ── Tree building ─────────────────────────────────────────────────────────

    pub fn child(mut self, child: View) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, views: Vec<View>) -> Self {
        self.children = views;
        self
    }

    pub fn padding(mut self, px: u32) -> Self {
        self.layout.padding = px;
        self
    }

    pub fn spacing(mut self, px: u32) -> Self {
        self.layout.spacing = px;
        self
    }

    pub fn fill_w(mut self) -> Self {
        self.layout.fill_width = true;
        self
    }

    pub fn fill_h(mut self) -> Self {
        self.layout.fill_height = true;
        self
    }

    pub fn width(mut self, w: u32) -> Self {
        self.layout.fixed_w = Some(w);
        self
    }

    pub fn height(mut self, h: u32) -> Self {
        self.layout.fixed_h = Some(h);
        self
    }

    pub fn with_id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }

    pub fn color(mut self, col: u32) -> Self {
        if let Some(w) = &mut self.widget {
            if let WidgetKind::Text { color, .. } = &mut w.kind {
                *color = Some(col);
            }
        }
        self
    }

    // ── Container constructors ────────────────────────────────────────────────

    /// Vertical stack of children
    pub fn column() -> Self {
        View::new(ViewKind::Column)
    }

    /// Horizontal row of children
    pub fn row() -> Self {
        View::new(ViewKind::Row)
    }

    /// Layered stack (children drawn on top of each other)
    pub fn stack() -> Self {
        View::new(ViewKind::Stack)
    }

    /// Scrollable container
    pub fn scroll() -> Self {
        View::new(ViewKind::Scroll)
    }

    /// Fixed padding around a single child
    pub fn padded(px: u32, child: View) -> Self {
        View::new(ViewKind::Pad(px)).child(child)
    }

    /// Centered child
    pub fn center(child: View) -> Self {
        View::new(ViewKind::Center).child(child)
    }

    /// Application window root
    pub fn window(title: &str) -> Self {
        View::new(ViewKind::Window(String::from(title)))
    }

    // ── Surface constructors (NDL-mapped) ─────────────────────────────────────

    /// Left navigation sidebar
    pub fn sidebar() -> Self {
        View::new(ViewKind::Sidebar)
    }

    /// Top toolbar
    pub fn toolbar() -> Self {
        View::new(ViewKind::Toolbar)
    }

    /// Main content area
    pub fn content() -> Self {
        View::new(ViewKind::Content)
    }

    /// Bottom status bar
    pub fn statusbar() -> Self {
        View::new(ViewKind::StatusBar)
    }

    // ── Leaf widget constructors ───────────────────────────────────────────────

    pub fn button(label: &str, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::button(label, id));
        v.id     = id;
        v
    }

    pub fn button_secondary(label: &str, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::button_secondary(label, id));
        v.id     = id;
        v
    }

    pub fn text(content: &str) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::text(content));
        v
    }

    pub fn heading(content: &str) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::heading(content));
        v
    }

    pub fn caption(content: &str) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::caption(content));
        v
    }

    pub fn card(title: &str, subtitle: &str, selected: bool) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::card(title, subtitle, selected));
        v.layout.fill_width = true;
        v
    }

    pub fn nav_item(label: &str, active: bool, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::nav_item(label, active, id));
        v.id     = id;
        v.layout.fill_width = true;
        v
    }

    pub fn toggle(label: &str, on: bool, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::toggle(label, on, id));
        v.id     = id;
        v
    }

    pub fn input(placeholder: &str, value: &str, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::input(placeholder, value, id));
        v.id     = id;
        v.layout.fill_width = true;
        v
    }

    pub fn progress(pct: u32, danger_at: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::progress(pct, danger_at));
        v.layout.fill_width = true;
        v
    }

    pub fn spacer() -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::spacer());
        v
    }

    pub fn list_view(items: Vec<String>, selected: Vec<String>, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::list_view(items, selected));
        v.id = id;
        v
    }

    pub fn grid_view(items: Vec<String>, selected: Vec<String>, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::grid_view(items, selected));
        v.id = id;
        v
    }

    pub fn tree_view(items: Vec<String>, expanded: Vec<String>, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::tree_view(items, expanded));
        v.id = id;
        v
    }

    pub fn breadcrumb(path: &str, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::breadcrumb(path));
        v.id = id;
        v
    }

    pub fn toolbar_actions(actions: Vec<String>, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::toolbar(actions));
        v.id = id;
        v
    }

    pub fn context_menu(actions: Vec<String>, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::context_menu(actions));
        v.id = id;
        v
    }

    pub fn split_view(left_pct: u32, id: u32) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::split_view(left_pct));
        v.id = id;
        v
    }

    pub fn separator() -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::separator());
        v.layout.fill_width = true;
        v
    }

    pub fn spacer_flexible() -> Self {
        let mut v = View::new(ViewKind::Spacer);
        v.layout.fill_height = true;
        v.layout.fill_width  = true;
        v
    }

    pub fn section_header(title: &str) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::section_header(title));
        v.layout.fill_width = true;
        v
    }

    pub fn status(label: &str, ok: bool) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::status(label, ok));
        v
    }

    pub fn label(key: &str, value: &str) -> Self {
        let mut v = View::new(ViewKind::Widget);
        v.widget = Some(Widget::label(key, value));
        v
    }
}

// ── View Kinds ────────────────────────────────────────────────────────────────

pub enum ViewKind {
    // Containers
    Window(String), // Root window node
    Column,         // Vertical stack
    Row,            // Horizontal stack
    Stack,          // Layered
    Scroll,         // Scrollable
    Pad(u32),       // Padding wrapper
    Center,         // Center content
    Spacer,         // Flexible empty space

    // Named surfaces (semantic containers)
    Sidebar,
    Toolbar,
    Content,
    StatusBar,

    // Leaf — contains a Widget
    Widget,
}
