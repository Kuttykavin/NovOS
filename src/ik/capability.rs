//! Capability-based security — zero-trust access tokens

use alloc::vec::Vec;
use spin::Mutex;

#[derive(Clone, Copy, PartialEq)]
pub enum Perm {
    Read = 1,
    Write = 2,
}

#[derive(Clone)]
pub struct Capability {
    pub id: u32,
    pub perm: Perm,
    pub holder: &'static str,
}

struct CapRegistry {
    caps: Vec<Capability>,
    next_id: u32,
}

impl CapRegistry {
    const fn new() -> Self {
        Self { caps: Vec::new(), next_id: 1 }
    }
}

static REGISTRY: Mutex<CapRegistry> = Mutex::new(CapRegistry::new());

pub fn issue(perm: Perm, holder: &'static str) -> u32 {
    let mut reg = REGISTRY.lock();
    let id = reg.next_id;
    reg.next_id += 1;
    reg.caps.push(Capability { id, perm, holder });
    id
}

pub fn check(cap_id: u32, required_id: u32) -> bool {
    cap_id == required_id
}

pub fn init() {
    issue(Perm::Read, "kernel");
    issue(Perm::Write, "kernel");
    crate::serial::print("CAP: Capability registry initialized.\n");
}

pub fn list() -> alloc::vec::Vec<alloc::string::String> {
    use alloc::format;
    let reg = REGISTRY.lock();
    reg.caps.iter().map(|c| {
        let p = if c.perm == Perm::Read { "READ" } else { "WRITE" };
        format!("  cap #{} {} holder={}", c.id, p, c.holder)
    }).collect()
}
