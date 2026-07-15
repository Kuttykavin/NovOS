use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

pub struct MetricsTracker {
    pub apps_launched: AtomicU32,
    pub apps_crashed: AtomicU32,
    pub ipc_messages: AtomicU32,
    pub service_requests: AtomicU32,
    pub permission_denials: AtomicU32,
    pub total_launch_time_ms: AtomicU64,
    pub total_frames: AtomicU64,
    pub total_frame_time_ms: AtomicU64,
}

impl MetricsTracker {
    pub const fn new() -> Self {
        MetricsTracker {
            apps_launched: AtomicU32::new(0),
            apps_crashed: AtomicU32::new(0),
            ipc_messages: AtomicU32::new(0),
            service_requests: AtomicU32::new(0),
            permission_denials: AtomicU32::new(0),
            total_launch_time_ms: AtomicU64::new(0),
            total_frames: AtomicU64::new(0),
            total_frame_time_ms: AtomicU64::new(0),
        }
    }

    pub fn inc_apps_launched(&self) {
        self.apps_launched.fetch_add(1, Ordering::Relaxed);
    }

    pub fn inc_apps_crashed(&self) {
        self.apps_crashed.fetch_add(1, Ordering::Relaxed);
    }

    pub fn inc_ipc_messages(&self) {
        self.ipc_messages.fetch_add(1, Ordering::Relaxed);
    }

    pub fn inc_service_requests(&self) {
        self.service_requests.fetch_add(1, Ordering::Relaxed);
    }

    pub fn inc_permission_denials(&self) {
        self.permission_denials.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_launch_time(&self, ms: u64) {
        self.total_launch_time_ms.fetch_add(ms, Ordering::Relaxed);
    }

    pub fn record_frame_time(&self, ms: u64) {
        self.total_frames.fetch_add(1, Ordering::Relaxed);
        self.total_frame_time_ms.fetch_add(ms, Ordering::Relaxed);
    }
}

pub static METRICS: MetricsTracker = MetricsTracker::new();
