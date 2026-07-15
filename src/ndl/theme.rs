//! NDL Theme Engine
//!
//! Manages global UI state including Day/Night modes, Track Mode,
//! and High-Vibration fallback layouts.

use spin::Mutex;
use crate::ndl::tokens::ColorMode;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EnvironmentMode {
    /// Standard garage/indoor environment
    Day,
    /// High-glare environment (e.g. outdoors, racing)
    Track,
    /// Low-light environment (e.g. nighttime driving)
    Night,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AccessibilityMode {
    Standard,
    /// Increases padding and hitboxes globally
    HighVibration,
    /// Color-blind adjustments
    Protanopia,
    Deuteranopia,
    Tritanopia,
}

pub struct ThemeState {
    pub env: EnvironmentMode,
    pub acc: AccessibilityMode,
    pub reduce_motion: bool,
}

impl ThemeState {
    pub const fn default() -> Self {
        Self {
            env: EnvironmentMode::Day,
            acc: AccessibilityMode::Standard,
            reduce_motion: false,
        }
    }

    /// Resolves the current theme state to a `ColorMode` for the token system.
    pub fn color_mode(&self) -> ColorMode {
        match self.env {
            EnvironmentMode::Track => ColorMode::Track,
            EnvironmentMode::Night => ColorMode::Night,
            EnvironmentMode::Day => ColorMode::Day,
        }
    }
}

pub static ACTIVE_THEME: Mutex<ThemeState> = Mutex::new(ThemeState::default());

pub fn current_theme() -> ThemeState {
    let theme = ACTIVE_THEME.lock();
    ThemeState {
        env: theme.env,
        acc: theme.acc,
        reduce_motion: theme.reduce_motion,
    }
}

pub fn set_environment(env: EnvironmentMode) {
    ACTIVE_THEME.lock().env = env;
}

pub fn set_accessibility(acc: AccessibilityMode) {
    ACTIVE_THEME.lock().acc = acc;
}

pub fn set_reduce_motion(reduce: bool) {
    ACTIVE_THEME.lock().reduce_motion = reduce;
}
