use alloc::string::String;
use crate::novui::view::{View, ViewKind};

pub struct Window;

impl Window {
    pub fn new(title: &str) -> WindowBuilder {
        WindowBuilder {
            title: String::from(title),
            subtitle: String::new(),
            resizable: true,
            min_w: 400,
            min_h: 300,
            content: None,
            toolbar: None,
            statusbar: None,
        }
    }
}

pub struct WindowBuilder {
    title: String,
    subtitle: String,
    resizable: bool,
    min_w: u32,
    min_h: u32,
    content: Option<View>,
    toolbar: Option<View>,
    statusbar: Option<View>,
}

impl WindowBuilder {
    pub fn subtitle(mut self, text: &str) -> Self {
        self.subtitle = String::from(text);
        self
    }

    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub fn min_size(mut self, w: u32, h: u32) -> Self {
        self.min_w = w;
        self.min_h = h;
        self
    }

    pub fn content(mut self, view: View) -> Self {
        self.content = Some(view);
        self
    }

    pub fn toolbar(mut self, view: View) -> Self {
        self.toolbar = Some(view);
        self
    }

    pub fn statusbar(mut self, view: View) -> Self {
        self.statusbar = Some(view);
        self
    }

    pub fn build(self) -> View {
        let mut win = View {
            kind: ViewKind::Window(self.title),
            children: alloc::vec::Vec::new(),
            layout: crate::novui::layout::LayoutSpec::default(),
            widget: None,
            id: 0,
        };

        if let Some(tb) = self.toolbar {
            win = win.child(tb);
        }

        if let Some(mut content) = self.content {
            content.layout.fill_height = true;
            content.layout.fill_width = true;
            win = win.child(content);
        } else {
            win = win.child(View::spacer_flexible());
        }

        if let Some(sb) = self.statusbar {
            win = win.child(sb);
        }

        win
    }
}
