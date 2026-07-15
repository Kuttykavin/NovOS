use crate::ui::dce::{DesktopCompositionEngine, CarbonWallpaper};
use alloc::boxed::Box;
use spin::Mutex;

use crate::ui::widgets::WidgetManager;

pub struct DesktopManager {
    dce: DesktopCompositionEngine,
    widgets: WidgetManager,
}

impl DesktopManager {
    pub fn new(dce: DesktopCompositionEngine) -> Self {
        DesktopManager {
            dce,
            widgets: WidgetManager::new(),
        }
    }

    pub fn tick(&mut self, frames: u64) {
        self.dce.update(frames);
        self.widgets.update(frames);
    }

    pub fn draw(&self) {
        self.dce.render();
        self.widgets.draw();
    }
}

pub static DESKTOP_MANAGER: Mutex<Option<DesktopManager>> = Mutex::new(None);

pub fn init() {
    let mut dce = DesktopCompositionEngine::new();
    dce.add_effect(Box::new(CarbonWallpaper::new()));
    *DESKTOP_MANAGER.lock() = Some(DesktopManager::new(dce));
    crate::ui::dock::init();
}

pub fn tick(frames: u64) {
    if let Some(dm) = DESKTOP_MANAGER.lock().as_mut() {
        dm.tick(frames);
    }
}

pub fn draw() {
    if let Some(dm) = DESKTOP_MANAGER.lock().as_ref() {
        dm.draw();
    }
    crate::ui::dock::draw();
}
