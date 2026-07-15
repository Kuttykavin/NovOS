//! NDL Design Tokens
//!
//! Strict semantic mapping of design values. No hardcoded pixels or hex
//! codes are allowed outside of this file.

use super::theme;

#[derive(Clone, Copy, PartialEq)]
pub enum ColorMode {
    Day,
    Night,
    Track,
}

// ── Colors ────────────────────────────────────────────────────────────────────
// Private raw palettes
const PALETTE_NIGHT_BG: u32 = 0x00_00_00_00;
const PALETTE_NIGHT_SURFACE: u32 = 0x00_10_10_10;
const PALETTE_DAY_BG: u32 = 0x00_07_07_09;
const PALETTE_DAY_SURFACE: u32 = 0x00_14_14_18;
const PALETTE_TRACK_BG: u32 = 0x00_00_00_00;
const PALETTE_TRACK_SURFACE: u32 = 0x00_22_22_22;

const PALETTE_RED: u32 = 0x00_22_22_EE; // BGR
const PALETTE_AMBER: u32 = 0x00_00_AA_FF;
const PALETTE_GREEN: u32 = 0x00_44_CC_00;
const PALETTE_BLUE: u32 = 0x00_FF_88_00;

pub struct SemanticColors;
impl SemanticColors {
    pub fn bg_base(mode: ColorMode) -> u32 {
        match mode {
            ColorMode::Day => PALETTE_DAY_BG,
            ColorMode::Night | ColorMode::Track => PALETTE_NIGHT_BG,
        }
    }

    pub fn surface(mode: ColorMode) -> u32 {
        match mode {
            ColorMode::Day => PALETTE_DAY_SURFACE,
            ColorMode::Night => PALETTE_NIGHT_SURFACE,
            ColorMode::Track => PALETTE_TRACK_SURFACE,
        }
    }

    pub fn danger() -> u32 { PALETTE_RED }
    pub fn warning() -> u32 { PALETTE_AMBER }
    pub fn safe() -> u32 { PALETTE_GREEN }
    pub fn primary() -> u32 { PALETTE_BLUE }

    pub fn text_primary(mode: ColorMode) -> u32 {
        match mode {
            ColorMode::Track => 0x00_FF_FF_FF,
            _ => 0x00_EE_EE_F0,
        }
    }
    
    pub fn text_secondary(mode: ColorMode) -> u32 {
        match mode {
            ColorMode::Track => 0x00_CC_CC_CC, // High contrast fallback
            _ => 0x00_88_88_98,
        }
    }

    pub fn border_subtle(mode: ColorMode) -> u32 {
        match mode {
            ColorMode::Track => 0x00_55_55_55,
            _ => 0x00_20_20_28,
        }
    }
}

// ── Spacing ───────────────────────────────────────────────────────────────────
pub struct Spacing;
impl Spacing {
    pub const XS: u32 = 4;
    pub const SM: u32 = 8;
    pub const MD: u32 = 16;
    pub const LG: u32 = 24;
    pub const XL: u32 = 32;

    /// Resolves spacing dynamically based on the Accessibility mode
    pub fn resolve(base: u32) -> u32 {
        let acc = theme::current_theme().acc;
        match acc {
            theme::AccessibilityMode::HighVibration => base + 8,
            _ => base,
        }
    }
}

// ── Radius ────────────────────────────────────────────────────────────────────
pub struct Radius;
impl Radius {
    pub const SM: u32 = 4;
    pub const MD: u32 = 8;
    pub const LG: u32 = 12;
}

// ── Helper ────────────────────────────────────────────────────────────────────
/// Convenience function for components to grab current colors easily
pub fn colors() -> (u32, u32, u32) {
    let mode = theme::current_theme().color_mode();
    (
        SemanticColors::bg_base(mode),
        SemanticColors::surface(mode),
        SemanticColors::text_primary(mode)
    )
}
