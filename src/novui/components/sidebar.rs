use alloc::vec::Vec;
use crate::novui::view::{View, ViewKind};

pub struct Sidebar;

impl Sidebar {
    pub fn new() -> SidebarBuilder {
        SidebarBuilder {
            header: None,
            items: Vec::new(),
            footer: None,
            collapsed: false,
        }
    }
}

pub struct SidebarBuilder {
    header: Option<View>,
    items: Vec<View>,
    footer: Option<View>,
    collapsed: bool,
}

impl SidebarBuilder {
    pub fn header(mut self, view: View) -> Self {
        self.header = Some(view);
        self
    }

    pub fn items(mut self, items: Vec<View>) -> Self {
        self.items = items;
        self
    }

    pub fn footer(mut self, view: View) -> Self {
        self.footer = Some(view);
        self
    }

    pub fn collapsed(mut self, is_collapsed: bool) -> Self {
        self.collapsed = is_collapsed;
        self
    }

    pub fn build(self) -> View {
        let mut sb = View {
            kind: ViewKind::Sidebar,
            children: Vec::new(),
            layout: crate::novui::layout::LayoutSpec::default(),
            widget: None,
            id: 0,
        };

        if let Some(h) = self.header {
            sb = sb.child(h);
        }

        let mut item_col = View::column().spacing(8).fill_h().fill_w();
        for item in self.items {
            item_col = item_col.child(item);
        }
        sb = sb.child(item_col);

        if let Some(f) = self.footer {
            sb = sb.child(f);
        }

        sb
    }
}
