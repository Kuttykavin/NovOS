use alloc::string::String;
use alloc::vec::Vec;
use crate::novui::view::{View, ViewKind};

pub struct Dialog;

impl Dialog {
    pub fn new() -> DialogBuilder {
        DialogBuilder {
            title: String::new(),
            description: String::new(),
            content: None,
            primary_action: None,
            secondary_action: None,
            destructive: false,
        }
    }
}

pub struct DialogBuilder {
    title: String,
    description: String,
    content: Option<View>,
    primary_action: Option<View>,
    secondary_action: Option<View>,
    destructive: bool,
}

impl DialogBuilder {
    pub fn title(mut self, text: &str) -> Self {
        self.title = String::from(text);
        self
    }

    pub fn description(mut self, text: &str) -> Self {
        self.description = String::from(text);
        self
    }

    pub fn content(mut self, view: View) -> Self {
        self.content = Some(view);
        self
    }

    pub fn primary_action(mut self, button: View) -> Self {
        self.primary_action = Some(button);
        self
    }

    pub fn secondary_action(mut self, button: View) -> Self {
        self.secondary_action = Some(button);
        self
    }

    pub fn destructive(mut self, is_destructive: bool) -> Self {
        self.destructive = is_destructive;
        self
    }

    pub fn build(self) -> View {
        let mut column = View::column().padding(24).spacing(16);
        column = column.child(View::heading(&self.title));
        
        if !self.description.is_empty() {
            column = column.child(View::text(&self.description));
        }

        if let Some(c) = self.content {
            column = column.child(c);
        }

        let mut actions = View::row().spacing(8);
        if let Some(s) = self.secondary_action {
            actions = actions.child(s);
        }
        if let Some(p) = self.primary_action {
            actions = actions.child(p);
        }

        column.child(actions)
    }
}

pub enum ToastType { Info, Success, Warning, Error }

pub struct Toast;

impl Toast {
    pub fn new() -> ToastBuilder {
        ToastBuilder {
            toast_type: ToastType::Info,
            message: String::new(),
            action: None,
            duration: 3000,
        }
    }
}

pub struct ToastBuilder {
    toast_type: ToastType,
    message: String,
    action: Option<(String, u32)>,
    duration: u64,
}

impl ToastBuilder {
    pub fn toast_type(mut self, t: ToastType) -> Self {
        self.toast_type = t;
        self
    }

    pub fn message(mut self, text: &str) -> Self {
        self.message = String::from(text);
        self
    }

    pub fn action(mut self, label: &str, id: u32) -> Self {
        self.action = Some((String::from(label), id));
        self
    }

    pub fn duration(mut self, ms: u64) -> Self {
        self.duration = ms;
        self
    }

    pub fn build(self) -> View {
        let mut row = View::row().padding(16).spacing(16);
        row = row.child(View::text(&self.message));
        if let Some((label, id)) = self.action {
            row = row.child(View::button_secondary(&label, id));
        }
        row
    }
}
