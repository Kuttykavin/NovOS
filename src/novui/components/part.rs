use alloc::string::String;
use crate::novui::view::{View, ViewKind};

#[derive(Clone, Copy, PartialEq)]
pub enum PartCondition {
    New,
    Used,
    Remanufactured,
}

pub struct PartCardBuilder {
    part_number: String,
    manufacturer: String,
    name: String,
    condition: PartCondition,
    is_compatible: bool,
    action: Option<View>,
}

impl PartCardBuilder {
    pub fn new() -> Self {
        Self {
            part_number: String::new(),
            manufacturer: String::new(),
            name: String::new(),
            condition: PartCondition::New,
            is_compatible: true,
            action: None,
        }
    }

    pub fn part_number(mut self, num: &str) -> Self {
        self.part_number = String::from(num);
        self
    }

    pub fn manufacturer(mut self, name: &str) -> Self {
        self.manufacturer = String::from(name);
        self
    }

    pub fn name(mut self, name: &str) -> Self {
        self.name = String::from(name);
        self
    }

    pub fn condition(mut self, condition: PartCondition) -> Self {
        self.condition = condition;
        self
    }

    pub fn compatibility(mut self, is_compatible: bool) -> Self {
        self.is_compatible = is_compatible;
        self
    }

    pub fn action(mut self, button: View) -> Self {
        self.action = Some(button);
        self
    }

    pub fn build(self) -> View {
        let title = alloc::format!("{} {}", self.manufacturer, self.name);
        let mut card = View::column().padding(16).spacing(8).color(crate::ndl::color::SURFACE_1);
        
        card = card.child(View::heading(&title));
        card = card.child(View::caption(&alloc::format!("PN: {}", self.part_number)));
        
        if self.is_compatible {
            card = card.child(View::status("Compatible", true));
        } else {
            card = card.child(View::status("Not Compatible", false));
        }
        
        if let Some(btn) = self.action {
            card = card.child(btn);
        }

        card
    }
}
