use alloc::string::String;
use crate::novui::view::{View, ViewKind};

pub struct VehicleCardBuilder {
    make: String,
    model: String,
    year: u32,
    nickname: String,
    image_src: String,
    telemetry_preview: Option<View>,
    status_badge: Option<View>,
    action_id: u32,
}

impl VehicleCardBuilder {
    pub fn new() -> Self {
        Self {
            make: String::new(),
            model: String::new(),
            year: 0,
            nickname: String::new(),
            image_src: String::new(),
            telemetry_preview: None,
            status_badge: None,
            action_id: 0,
        }
    }

    pub fn make_model_year(mut self, make: &str, model: &str, year: u32) -> Self {
        self.make = String::from(make);
        self.model = String::from(model);
        self.year = year;
        self
    }

    pub fn nickname(mut self, name: &str) -> Self {
        self.nickname = String::from(name);
        self
    }

    pub fn image(mut self, src: &str) -> Self {
        self.image_src = String::from(src);
        self
    }

    pub fn telemetry_preview(mut self, view: View) -> Self {
        self.telemetry_preview = Some(view);
        self
    }

    pub fn status(mut self, badge: View) -> Self {
        self.status_badge = Some(badge);
        self
    }

    pub fn on_select(mut self, id: u32) -> Self {
        self.action_id = id;
        self
    }

    pub fn build(self) -> View {
        let title = if self.nickname.is_empty() {
            alloc::format!("{} {} {}", self.year, self.make, self.model)
        } else {
            self.nickname.clone()
        };
        let subtitle = if !self.nickname.is_empty() {
            alloc::format!("{} {} {}", self.year, self.make, self.model)
        } else {
            String::new()
        };

        let mut card = View::card(&title, &subtitle, false);
        if self.action_id != 0 {
            card.id = self.action_id;
        }
        card
    }
}

pub struct GarageCard;
impl GarageCard {
    pub fn new() -> VehicleCardBuilder {
        VehicleCardBuilder::new() // Will eventually have unique styling
    }
}
