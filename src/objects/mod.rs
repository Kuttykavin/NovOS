//! Living object store — persistent versioned objects (NovOS vision layer)

use alloc::string::String;
use alloc::vec::Vec;
use spin::Mutex;
use crate::ik::capability::{self, Perm};

#[derive(Clone, Copy, PartialEq)]
pub enum ObjectType {
    Vehicle,
    Config,
    Log,
    Generic,
}

#[derive(Clone)]
pub struct ObjectVersion {
    pub version: u32,
    pub data: Vec<u8>,
    pub tick: u64,
}

#[derive(Clone)]
pub struct LivingObject {
    pub id: u32,
    pub name: String,
    pub object_type: ObjectType,
    pub versions: Vec<ObjectVersion>,
    pub read_cap: u32,
    pub write_cap: u32,
}

pub struct ObjectStore {
    pub objects: Vec<LivingObject>,
    next_id: u32,
}

impl ObjectStore {
    pub const fn new() -> Self {
        Self { objects: Vec::new(), next_id: 1 }
    }

    pub fn create(&mut self, name: &str, kind: ObjectType, initial: &[u8]) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let read_cap = capability::issue(Perm::Read, "user");
        let write_cap = capability::issue(Perm::Write, "user");
        self.objects.push(LivingObject {
            id,
            name: String::from(name),
            object_type: kind,
            versions: {
                let mut v = Vec::new();
                v.push(ObjectVersion {
                    version: 1,
                    data: initial.to_vec(),
                    tick: crate::timer::ticks(),
                });
                v
            },
            read_cap,
            write_cap,
        });
        id
    }

    pub fn get(&self, id: u32) -> Option<&LivingObject> {
        self.objects.iter().find(|o| o.id == id)
    }

    pub fn write(&mut self, id: u32, cap: u32, data: &[u8]) -> Result<u32, &'static str> {
        let obj = self.objects.iter_mut().find(|o| o.id == id).ok_or("Object not found")?;
        if !capability::check(cap, obj.write_cap) {
            return Err("Write capability denied");
        }
        let ver = obj.versions.last().map(|v| v.version + 1).unwrap_or(1);
        obj.versions.push(ObjectVersion {
            version: ver,
            data: data.to_vec(),
            tick: crate::timer::ticks(),
        });
        Ok(ver)
    }

    pub fn read(&self, id: u32, cap: u32) -> Result<&[u8], &'static str> {
        let obj = self.objects.iter().find(|o| o.id == id).ok_or("Object not found")?;
        if !capability::check(cap, obj.read_cap) {
            return Err("Read capability denied");
        }
        obj.versions.last().map(|v| v.data.as_slice()).ok_or("No versions")
    }
}

pub static STORE: Mutex<ObjectStore> = Mutex::new(ObjectStore::new());

pub fn init() {
    let mut store = STORE.lock();
    store.create("system.boot", ObjectType::Log, b"NovOS object store online.\n");
    store.create("garage.meta", ObjectType::Config, b"default garage object\n");
    crate::serial::print("OBJ: Living object store initialized.\n");
}

pub fn list_summary() -> Vec<String> {
    use alloc::format;
    let store = STORE.lock();
    store.objects.iter().map(|o| {
        format!("  #{} {} (v{}, caps r={}/w={})",
            o.id, o.name, o.versions.len(), o.read_cap, o.write_cap)
    }).collect()
}
