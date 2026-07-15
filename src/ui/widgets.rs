use alloc::vec::Vec;
use alloc::boxed::Box;
use crate::framebuffer::FB;
use crate::ndl::{color, spacing, component};
use crate::ndl::typography::{self, TypeRole};

pub trait DesktopWidget: Send {
    fn update(&mut self, frames: u64);
    fn draw(&self, x: u32, y: u32);
    fn width(&self) -> u32;
    fn height(&self) -> u32;
}

// ── Clock Widget ──────────────────────────────────────────────────────────────

pub struct ClockWidget {
    tick: u64,
}

impl ClockWidget {
    pub fn new() -> Self {
        ClockWidget { tick: 0 }
    }
}

impl DesktopWidget for ClockWidget {
    fn update(&mut self, frames: u64) {
        self.tick += frames;
    }

    fn draw(&self, x: u32, y: u32) {
        let fb = FB.lock();
        if !fb.ready { return; }

        let w = self.width();
        let h = self.height();
        
        // Soft background
        crate::ndl::draw_panel(&fb, x, y, w, h, color::SURFACE_1, color::TRANSPARENT);

        // Mock Time
        typography::display_l(&fb, x + spacing::LG, y + spacing::LG, "10:42 AM", color::TEXT_PRIMARY);
        typography::body(&fb, x + spacing::LG, y + spacing::LG + TypeRole::DisplayL.line_height(), 
            "Tuesday, October 24", color::TEXT_SECONDARY);
    }

    fn width(&self) -> u32 { 240 }
    fn height(&self) -> u32 { 100 }
}

// ── Garage Status Widget ──────────────────────────────────────────────────────

pub struct GarageWidget {
    tick: u64,
}

impl GarageWidget {
    pub fn new() -> Self {
        GarageWidget { tick: 0 }
    }
}

impl DesktopWidget for GarageWidget {
    fn update(&mut self, frames: u64) {
        self.tick += frames;
    }

    fn draw(&self, x: u32, y: u32) {
        let fb = FB.lock();
        if !fb.ready { return; }

        let w = self.width();
        let h = self.height();

        let acc = crate::ndl::accent();

        crate::ndl::draw_panel(&fb, x, y, w, h, color::SURFACE_1, acc);
        fb.fill_rect(x, y, w, component::TITLEBAR_H, color::SURFACE_2);
        
        typography::body(&fb, x + spacing::MD, y + spacing::SM, "Active Vehicle", color::TEXT_PRIMARY);

        // Draw vehicle status
        let vy = y + component::TITLEBAR_H + spacing::MD;
        typography::heading(&fb, x + spacing::MD, vy, "2002 Nissan Skyline GT-R", color::TEXT_PRIMARY);
        typography::caption(&fb, x + spacing::MD, vy + TypeRole::Heading.line_height(), "Status: Tuned | 320 HP");
    }

    fn width(&self) -> u32 { 320 }
    fn height(&self) -> u32 { 120 }
}

// ── Widget Manager ────────────────────────────────────────────────────────────

pub struct WidgetManager {
    widgets: Vec<Box<dyn DesktopWidget>>,
}

impl WidgetManager {
    pub fn new() -> Self {
        let mut m = WidgetManager {
            widgets: Vec::new(),
        };
        m.widgets.push(Box::new(ClockWidget::new()));
        m.widgets.push(Box::new(GarageWidget::new()));
        m
    }

    pub fn update(&mut self, frames: u64) {
        for w in &mut self.widgets {
            w.update(frames);
        }
    }

    pub fn draw(&self) {
        let fb = FB.lock();
        if !fb.ready { return; }
        let sw = fb.width;
        drop(fb);

        // Layout widgets on the right side of the screen
        let mut current_y = spacing::LG + component::HEADER_H;
        
        for w in &self.widgets {
            let x = sw - w.width() - spacing::LG;
            w.draw(x, current_y);
            current_y += w.height() + spacing::MD;
        }
    }
}
