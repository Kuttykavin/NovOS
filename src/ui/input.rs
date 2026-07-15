use alloc::string::String;
use alloc::vec::Vec;
use spin::Mutex;
use crate::apps;
use crate::wm;
use crate::ui::desktop;
use crate::ui::nova;

pub const KEY_F2: u8 = 0x82;
pub const KEY_UP: u8 = 0x83;
pub const KEY_DOWN: u8 = 0x84;
pub const KEY_LEFT: u8 = 0x85;
pub const KEY_RIGHT: u8 = 0x86;
pub const KEY_DEL: u8 = 0x7F;

#[derive(Clone, Copy, PartialEq)]
pub enum FocusTarget {
    Nova,
    Dock,
    Window(u32), // window ID
    Desktop,
}

pub struct FocusManager {
    pub current: FocusTarget,
}

impl FocusManager {
    pub const fn new() -> Self {
        FocusManager {
            current: FocusTarget::Desktop,
        }
    }

    pub fn set_focus(&mut self, target: FocusTarget) {
        self.current = target;
    }
}

pub static FOCUS: Mutex<FocusManager> = Mutex::new(FocusManager::new());

pub struct InputManager;

impl InputManager {
    pub fn handle_key(c: u8) {
        let mut focus = FOCUS.lock();
        
        // Super key or Ctrl+Space always toggles Nova
        if c == 0x01 { // we map Ctrl+A (0x01) to Nova for now
            if focus.current == FocusTarget::Nova {
                nova::close();
                focus.current = FocusTarget::Desktop; // or restore previous
            } else {
                nova::open();
                focus.current = FocusTarget::Nova;
            }
            crate::ui::request_redraw();
            return;
        }

        let target = focus.current;
        drop(focus); // MUST drop lock before dispatching to prevent deadlocks

        match target {
            FocusTarget::Nova => {
                nova::handle_key(c);
            }
            FocusTarget::Dock => {
                // Dock keyboard navigation
            }
            FocusTarget::Window(id) => {
                // Route to window manager / apps
                apps::handle_key(c);
            }
            FocusTarget::Desktop => {
                // Background hotkeys
                apps::handle_key(c);
            }
        }
    }

    pub fn modifiers() -> (bool, bool, bool) {
        let m = crate::ik::interrupts::without_interrupts(|| *crate::ik::drivers::keyboard::MODIFIERS.lock());
        (m.ctrl, m.shift, m.alt)
    }
}
