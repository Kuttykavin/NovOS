//! NovOS Platform Layer
//!
//! This is the infrastructure that sits between the kernel and applications.
//! Every major OS has this. NovOS calls it the Platform Layer.
//!
//! Subsystems:
//!   manifest   — App identity, version, permissions declaration
//!   lifecycle  — App launch, suspend, resume, kill, crash recovery
//!   permissions — Per-app permission grants
//!   events     — System-wide event bus
//!   services   — Background system services
//!
//! North Star:
//!   "Every interaction should feel as refined as driving a premium car."
//!
//! This principle governs every decision in this module.

pub mod manifest;
pub mod lifecycle;
pub mod permissions;
pub mod events;
pub mod services;
pub mod notify;
pub mod renderer;
pub mod clipboard;
pub mod mime;
