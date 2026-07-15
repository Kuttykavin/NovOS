pub mod manifest;
pub mod registry;
pub mod ipc;
pub mod services;
pub mod permissions;
pub mod lifecycle;
pub mod metrics;
pub mod loader;
pub mod security;
pub mod events;
pub mod session;
pub mod novpack;

pub fn init() {
    crate::serial::print("NovRuntime: Initializing Heartbeat...\n");
    crate::platform::events::init();
    permissions::init();
    registry::init();
    services::init();
    ipc::init();
    lifecycle::init();
    loader::init();
    security::init();
    events::init();
    session::init();
    novpack::daemon::start();
    crate::serial::print("NovRuntime: Heartbeat active.\n");
}
