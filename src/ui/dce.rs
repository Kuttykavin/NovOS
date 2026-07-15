use crate::framebuffer::{FB, color};
use crate::ndl;
use alloc::boxed::Box;
use alloc::vec::Vec;

pub trait DesktopEffect: core::marker::Send {
    fn update(&mut self, frames: u64);
    fn render(&self, fb_w: u32, fb_h: u32);
}

pub struct DesktopCompositionEngine {
    effects: Vec<Box<dyn DesktopEffect>>,
}

impl DesktopCompositionEngine {
    pub fn new() -> Self {
        DesktopCompositionEngine {
            effects: Vec::new(),
        }
    }

    pub fn add_effect(&mut self, effect: Box<dyn DesktopEffect>) {
        self.effects.push(effect);
    }

    pub fn update(&mut self, frames: u64) {
        for effect in &mut self.effects {
            effect.update(frames);
        }
    }

    pub fn render(&self) {
        let fb = FB.lock();
        let w = fb.width;
        let h = fb.height;
        drop(fb); // drop lock before rendering if effects need to draw

        for effect in &self.effects {
            effect.render(w, h);
        }
    }
}

pub struct CarbonWallpaper {
    pub tick: u64,
}

impl CarbonWallpaper {
    pub fn new() -> Self {
        CarbonWallpaper { tick: 0 }
    }
}

impl DesktopEffect for CarbonWallpaper {
    fn update(&mut self, frames: u64) {
        self.tick = frames;
    }

    fn render(&self, w: u32, h: u32) {
        let mut fb = FB.lock();
        
        // Deep premium dark background (Carbon)
        let bg_color = ndl::color::SURFACE_0;
        fb.fill_rect(0, 0, w, h, bg_color);
        
        // Very subtle gradient/particles
        let offset = (self.tick / 2) % 40;
        for y in (0..h).step_by(40) {
            for x in (0..w).step_by(40) {
                let px = x + (offset as u32);
                let py = y + (offset as u32);
                if px < w && py < h {
                    fb.fill_rect(px, py, 1, 1, ndl::color::SURFACE_2);
                }
            }
        }
    }
}
