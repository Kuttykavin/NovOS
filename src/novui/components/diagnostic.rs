use alloc::string::String;
use crate::novui::view::{View, ViewKind};

#[derive(Clone, Copy, PartialEq)]
pub enum Severity {
    Normal,
    Warning,
    Critical,
    Fatal,
}

pub struct DiagnosticBadgeBuilder {
    code: String,
    description: String,
    severity: Severity,
    action: Option<View>,
}

impl DiagnosticBadgeBuilder {
    pub fn new() -> Self {
        Self {
            code: String::new(),
            description: String::new(),
            severity: Severity::Normal,
            action: None,
        }
    }

    pub fn code(mut self, code: &str) -> Self {
        self.code = String::from(code);
        self
    }

    pub fn description(mut self, text: &str) -> Self {
        self.description = String::from(text);
        self
    }

    pub fn severity(mut self, s: Severity) -> Self {
        self.severity = s;
        self
    }

    pub fn action(mut self, button: View) -> Self {
        self.action = Some(button);
        self
    }

    pub fn build(self) -> View {
        let is_ok = self.severity == Severity::Normal;
        let mut row = View::row().spacing(12).padding(8).color(crate::ndl::color::SURFACE_2);
        
        row = row.child(View::status(&self.code, is_ok));
        row = row.child(View::text(&self.description).fill_w());
        
        if let Some(btn) = self.action {
            row = row.child(btn);
        }
        
        row
    }
}
