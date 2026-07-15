//! NovUI — NovOS Application Framework
//!
//! The declarative framework for building NovOS apps.
//! Every first-party and third-party app uses NovUI.
//!
//! Pipeline:
//!   App::build() → View Tree → Layout → Renderer → Canvas → Framebuffer
//!
//! Philosophy: "Everything is a Surface."
//!
//! The kernel never knows NovUI exists.
//! Dependency direction: Kernel → Services → NDL → NovUI → Applications

pub mod app;
pub mod view;
pub mod widget;
pub mod layout;
pub mod state;
pub mod render;
pub mod devoverlay;
pub mod focus;
pub mod components;
