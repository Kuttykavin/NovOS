use alloc::string::String;
use alloc::vec::Vec;
use crate::novui::view::{View, ViewKind};

pub struct TimelineBuilder {
    events: Vec<(String, String, String)>,
    descending: bool,
    interactive: bool,
}

impl TimelineBuilder {
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            descending: true,
            interactive: false,
        }
    }

    pub fn add_event(mut self, date: &str, title: &str, description: &str) -> Self {
        self.events.push((String::from(date), String::from(title), String::from(description)));
        self
    }

    pub fn sort_descending(mut self, desc: bool) -> Self {
        self.descending = desc;
        self
    }

    pub fn interactive(mut self, is_interactive: bool) -> Self {
        self.interactive = is_interactive;
        self
    }

    pub fn build(self) -> View {
        let mut col = View::column().spacing(16);
        for (date, title, desc) in self.events {
            let row = View::row().spacing(16)
                .child(View::caption(&date).width(80))
                .child(View::column().child(View::heading(&title)).child(View::text(&desc)));
            col = col.child(row);
        }
        col
    }
}

pub struct BuildTimelineBuilder {
    timeline: TimelineBuilder,
    total_cost: f64,
    show_cost: bool,
}

impl BuildTimelineBuilder {
    pub fn new() -> Self {
        Self {
            timeline: TimelineBuilder::new(),
            total_cost: 0.0,
            show_cost: false,
        }
    }

    pub fn add_mod(mut self, date: &str, part_name: &str, cost: f64, installed: bool) -> Self {
        let status = if installed { "Installed" } else { "Planned" };
        let desc = alloc::format!("{} - ${:.2}", status, cost);
        self.timeline = self.timeline.add_event(date, part_name, &desc);
        self.total_cost += cost;
        self
    }

    pub fn total_investment(mut self, show: bool) -> Self {
        self.show_cost = show;
        self
    }

    pub fn build(self) -> View {
        let mut view = self.timeline.build();
        if self.show_cost {
            let header = View::row().child(View::heading("Total Investment:")).child(View::text(&alloc::format!("${:.2}", self.total_cost)));
            view = View::column().spacing(24).child(header).child(view);
        }
        view
    }
}
