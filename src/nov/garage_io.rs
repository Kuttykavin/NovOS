//! Garage profile serialization for VFS persistence

use super::{Vehicle, ServiceRecord};
use alloc::string::String;
use alloc::format;

pub fn serialize_vehicle(v: &Vehicle) -> String {
    let mut s = format!(
        "year: {}\nmake: {}\nmodel: {}\nvin: {}\nhp: {}\ntorque: {}\nmileage: {}\nstatus: {}\n",
        v.year, v.make, v.model, v.vin, v.hp, v.torque, v.mileage, v.status
    );
    for record in &v.service_history {
        s.push_str(&format!("service: {} | {}\n", record.mileage, record.description));
    }
    s
}

pub fn vehicle_filename(v: &Vehicle) -> String {
    let mut name = String::new();
    for c in v.model.chars() {
        if c.is_alphanumeric() {
            name.push(c.to_ascii_lowercase());
        } else if c.is_whitespace() || c == '-' || c == '_' {
            if !name.ends_with('_') {
                name.push('_');
            }
        }
    }
    while name.ends_with('_') {
        name.pop();
    }
    format!("{}.txt", name)
}

pub fn deserialize_vehicle(content: &str) -> Result<Vehicle, &'static str> {
    let mut year = 0;
    let mut make = String::new();
    let mut model = String::new();
    let mut vin = String::new();
    let mut hp = 0;
    let mut torque = 0;
    let mut mileage = 0;
    let mut status = String::new();
    let mut service_history = alloc::vec::Vec::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, ':');
        let key = parts.next().ok_or("Invalid line format")?.trim();
        let val = parts.next().ok_or("Invalid line format")?.trim();

        match key {
            "year" => year = val.parse().map_err(|_| "Invalid year")?,
            "make" => make = String::from(val),
            "model" => model = String::from(val),
            "vin" => vin = String::from(val),
            "hp" => hp = val.parse().map_err(|_| "Invalid HP")?,
            "torque" => torque = val.parse().map_err(|_| "Invalid torque")?,
            "mileage" => mileage = val.parse().map_err(|_| "Invalid mileage")?,
            "status" => status = String::from(val),
            "service" => {
                let mut s_parts = val.splitn(2, '|');
                let s_mileage_str = s_parts.next().ok_or("Invalid service mileage")?.trim();
                let s_desc = s_parts.next().ok_or("Invalid service description")?.trim();
                service_history.push(ServiceRecord {
                    mileage: s_mileage_str.parse().map_err(|_| "Invalid service mileage value")?,
                    description: String::from(s_desc),
                });
            }
            _ => {}
        }
    }

    if model.is_empty() {
        return Err("Model is missing");
    }

    Ok(Vehicle {
        year, make, model, vin, hp, torque, mileage, status, service_history,
    })
}

pub fn save_all_to_vfs() -> usize {
    let db = super::GARAGE.lock();
    let mut count = 0;
    for v in &db.vehicles {
        let path = format!("/garage/{}", vehicle_filename(v));
        if crate::fs::write_file(&path, serialize_vehicle(v).into_bytes()).is_ok() {
            count += 1;
        }
    }
    count
}

pub fn load_all_from_vfs() -> bool {
    let entries = match crate::fs::list_dir("/garage") {
        Ok(e) => e,
        Err(_) => return false,
    };

    let mut loaded = alloc::vec::Vec::new();
    for (name, is_dir) in entries {
        if is_dir || !name.ends_with(".txt") {
            continue;
        }
        let path = format!("/garage/{}", name);
        if let Ok(bytes) = crate::fs::read_file(&path) {
            if let Ok(content) = core::str::from_utf8(&bytes) {
                if let Ok(v) = deserialize_vehicle(content) {
                    loaded.push(v);
                }
            }
        }
    }

    if loaded.is_empty() {
        return false;
    }
    let mut db = super::GARAGE.lock();
    db.vehicles = loaded;
    true
}
