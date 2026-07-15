//! NDL Principles
//!
//! These are above everything else in NovOS design.
//! Every decision — kernel, UI, animation, sound, language — is measured
//! against these principles before it ships.
//!
//! Version: NDL 1.0
//!
//! ══════════════════════════════════════════════════════════════════
//!
//! PRINCIPLE 1: Clarity before decoration.
//!   Information must be instantly readable.
//!   Never add visual complexity to make something look designed.
//!   Good design is invisible.
//!
//! PRINCIPLE 2: Motion should communicate, never distract.
//!   Every animation has a purpose.
//!   Animations teach the user where things come from and where they go.
//!   They are never decorative.
//!
//! PRINCIPLE 3: Whitespace is luxury.
//!   Empty space is not wasted space.
//!   Breathing room is a feature.
//!   Compression is the enemy of premium.
//!
//! PRINCIPLE 4: Every pixel has a purpose.
//!   Nothing appears on screen without reason.
//!   If removing an element makes something clearer — remove it.
//!
//! PRINCIPLE 5: Automotive inspiration, not imitation.
//!   NovOS should feel like it was designed by people who love cars.
//!   It should NOT look like a car.
//!   The identity is in the details — not the gauges.
//!
//! PRINCIPLE 6: Never sacrifice usability for style.
//!   The most beautiful interface is the one that works perfectly.
//!   Style enhances function. It never replaces it.
//!
//! PRINCIPLE 7: The OS should disappear behind the user's work.
//!   When someone is writing, they should see their document.
//!   When someone is in the garage, they should see their car.
//!   NovOS steps back and lets the user's world be the foreground.
//!
//! PRINCIPLE 8: One language. Every surface.
//!   The NCL ensures every user sees NovOS in their language level.
//!   The NDL ensures every screen follows the same visual grammar.
//!   Consistency is the highest form of quality.
//!
//! PRINCIPLE 9: Premium is earned through details.
//!   The 1px border matters.
//!   The 4ms easing difference matters.
//!   The silence between sounds matters.
//!   Premium is not loudness — it is precision.
//!
//! PRINCIPLE 10: Build for the long run.
//!   NDL 1.0 should still feel right in NDL 3.0.
//!   Foundations that are built for change last forever.
//!   Foundations built for speed break on day two.
//!
//! ══════════════════════════════════════════════════════════════════
//!
//! NDL VERSION HISTORY
//!   NDL 1.0 — Foundation (current)
//!     Color Engine, Motion Engine, Sound Engine
//!     Typography System, Component Library
//!     Automotive Language Engine integration
//!     NDL Inspector (Ctrl+Shift+I)
//!
//!   NDL 2.0 — Platform (planned)
//!     SDK + developer documentation
//!     Native UI toolkit for third-party apps
//!     Accessibility layer
//!     Icon system specification
//!
//!   NDL 3.0 — Ecosystem (future)
//!     Community accent packs (NDL-compliant only)
//!     Wallpaper engine
//!     Compositor + window server separation
//!     NDL versioning in app manifests

/// NDL version — apps can target a specific version
pub const NDL_VERSION_MAJOR: u32 = 1;
pub const NDL_VERSION_MINOR: u32 = 0;
pub const NDL_VERSION_PATCH: u32 = 0;

pub fn version() -> &'static str {
    "NDL 1.0.0"
}
