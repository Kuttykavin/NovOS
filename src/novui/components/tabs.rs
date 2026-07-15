use alloc::string::String;
use alloc::vec::Vec;
use crate::novui::view::{View, ViewKind};

pub struct Tabs;

impl Tabs {
    pub fn new() -> TabsBuilder {
        TabsBuilder {
            default_tab: 0,
            tabs: Vec::new(),
        }
    }
}

pub struct TabsBuilder {
    default_tab: usize,
    tabs: Vec<(String, View)>,
}

impl TabsBuilder {
    pub fn default_tab(mut self, index: usize) -> Self {
        self.default_tab = index;
        self
    }

    pub fn tab(mut self, label: &str, content: View) -> Self {
        self.tabs.push((String::from(label), content));
        self
    }

    pub fn build(self) -> View {
        let mut col = View::column();
        
        // Build tab bar
        let mut tab_bar = View::row().spacing(8);
        for (i, (label, _)) in self.tabs.iter().enumerate() {
            let active = i == self.default_tab;
            tab_bar = tab_bar.child(View::nav_item(label, active, 1000 + i as u32));
        }
        
        col = col.child(tab_bar);
        
        // Active content
        if let Some((_, content)) = self.tabs.into_iter().nth(self.default_tab) {
            col = col.child(content.fill_h().fill_w());
        }

        col
    }
}
