use alloc::string::String;
use alloc::vec::Vec;
use crate::novui::view::{View, ViewKind};

pub struct Menu;

impl Menu {
    pub fn new() -> MenuBuilder {
        MenuBuilder {
            items: Vec::new(),
        }
    }
}

pub enum MenuItem {
    Action { label: String, id: u32, destructive: bool },
    Divider,
    SubMenu { label: String, menu: View },
}

pub struct MenuBuilder {
    items: Vec<MenuItem>,
}

impl MenuBuilder {
    pub fn item(mut self, label: &str, id: u32) -> Self {
        self.items.push(MenuItem::Action {
            label: String::from(label),
            id,
            destructive: false,
        });
        self
    }

    pub fn destructive_item(mut self, label: &str, id: u32) -> Self {
        self.items.push(MenuItem::Action {
            label: String::from(label),
            id,
            destructive: true,
        });
        self
    }

    pub fn divider(mut self) -> Self {
        self.items.push(MenuItem::Divider);
        self
    }

    pub fn sub_menu(mut self, label: &str, menu: View) -> Self {
        self.items.push(MenuItem::SubMenu {
            label: String::from(label),
            menu,
        });
        self
    }

    pub fn build(self) -> View {
        let mut actions = Vec::new();
        // Since View::context_menu currently only accepts a Vec<String>, 
        // we map it here. In a future update, we'll expand the ContextMenu widget.
        for item in self.items {
            match item {
                MenuItem::Action { label, .. } => actions.push(label),
                MenuItem::Divider => actions.push(String::from("-")),
                MenuItem::SubMenu { label, .. } => actions.push(label + " >"),
            }
        }
        View::context_menu(actions, 0)
    }
}
