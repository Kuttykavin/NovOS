use alloc::string::String;
use alloc::collections::BTreeMap;
use spin::Mutex;

static SERVICE_REGISTRY: Mutex<ServiceRegistry> = Mutex::new(ServiceRegistry::new());

pub struct ServiceRegistry {
    services: BTreeMap<String, u64>, // Maps service name to the PID of the process running it
}

impl ServiceRegistry {
    pub const fn new() -> Self {
        Self {
            services: BTreeMap::new(),
        }
    }

    pub fn register(&mut self, name: &str, pid: u64) {
        use alloc::format;
        crate::serial::print(&format!("NovRuntime: Service registered: '{}' at PID {}\n", name, pid));
        self.services.insert(String::from(name), pid);
    }

    pub fn lookup(&self, name: &str) -> Option<u64> {
        self.services.get(name).copied()
    }
}

pub fn init() {
    // Register platform services
    let mut reg = SERVICE_REGISTRY.lock();
    reg.register("clipboard", 100);
    reg.register("mime", 101);
    reg.register("notifications", 102);
}

pub fn register_service(name: &str, pid: u64) {
    SERVICE_REGISTRY.lock().register(name, pid);
}

pub fn lookup_service(name: &str) -> Option<u64> {
    crate::runtime::metrics::METRICS.inc_service_requests();
    SERVICE_REGISTRY.lock().lookup(name)
}
