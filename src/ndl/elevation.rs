//! NDL Glass/Elevation Engine
//!
//! Handles overlay opacity and blur calculations without using drop shadows,
//! providing visual hierarchy in glaring environments.

pub struct Elevation;

impl Elevation {
    /// Level 0: Background (0% opacity overlay)
    pub const BASE: u32 = 0;
    /// Level 1: Standard Panels (5% lighter)
    pub const PANEL: u32 = 1;
    /// Level 2: Floating Overlays (15% lighter + outline)
    pub const OVERLAY: u32 = 2;
    /// Level 3: Modal/Dialog (30% lighter + block background)
    pub const MODAL: u32 = 3;

    /// Calculates the artificial "lift" color by lightening the base color
    pub fn get_surface_color(base_color: u32, elevation_level: u32) -> u32 {
        if elevation_level == 0 {
            return base_color;
        }

        // BGR format: 0x00BBGGRR
        let b = (base_color >> 16) & 0xFF;
        let g = (base_color >> 8) & 0xFF;
        let r = base_color & 0xFF;

        let boost = elevation_level * 12; // +12 per level

        let b2 = (b + boost).min(255);
        let g2 = (g + boost).min(255);
        let r2 = (r + boost).min(255);

        (b2 << 16) | (g2 << 8) | r2
    }
}
