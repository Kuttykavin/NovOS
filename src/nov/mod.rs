//! NOV Assistant — NovOS AI Interface
//!
//! Stage 9: NOV Intelligence Engine
//! The voice and brain of NovOS, managing vehicle structures, diagnostic queries,
//! and maintenance schedules.

use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;
use spin::Mutex;

mod garage_io;
pub use garage_io::{serialize_vehicle, vehicle_filename, deserialize_vehicle, save_all_to_vfs, load_all_from_vfs};

#[derive(Clone)]
pub struct ServiceRecord {
    pub mileage: u32,
    pub description: String,
}

#[derive(Clone)]
pub struct Vehicle {
    pub year: u32,
    pub make: String,
    pub model: String,
    pub vin: String,
    pub hp: u32,
    pub torque: u32,
    pub mileage: u32,
    pub status: String,
    pub service_history: Vec<ServiceRecord>,
}

pub struct GarageDB {
    pub vehicles: Vec<Vehicle>,
}

impl GarageDB {
    pub const fn new() -> Self {
        Self {
            vehicles: Vec::new(),
        }
    }

    pub fn init_defaults(&mut self) {
        let mut car1 = Vehicle {
            year: 1999,
            make: String::from("Nissan"),
            model: String::from("Skyline GT-R R34"),
            vin: String::from("JN1GFNR34U0010420"),
            hp: 450,
            torque: 400,
            mileage: 62000,
            status: String::from("Stage 2 Build"),
            service_history: Vec::new(),
        };
        car1.service_history.push(ServiceRecord {
            mileage: 50000,
            description: String::from("T3 Speed Turbo Upgrade"),
        });
        car1.service_history.push(ServiceRecord {
            mileage: 55000,
            description: String::from("Apex Performance Exhaust"),
        });
        car1.service_history.push(ServiceRecord {
            mileage: 60000,
            description: String::from("HKS Coilover Install"),
        });

        let mut car2 = Vehicle {
            year: 1994,
            make: String::from("Toyota"),
            model: String::from("Supra MK4"),
            vin: String::from("JZA800094210"),
            hp: 320,
            torque: 315,
            mileage: 45000,
            status: String::from("Stock"),
            service_history: Vec::new(),
        };
        car2.service_history.push(ServiceRecord {
            mileage: 30000,
            description: String::from("Timing Belt Replaced"),
        });
        car2.service_history.push(ServiceRecord {
            mileage: 40000,
            description: String::from("Spark Plugs & Oil Change"),
        });

        let mut car3 = Vehicle {
            year: 1997,
            make: String::from("Mazda"),
            model: String::from("RX-7 FD"),
            vin: String::from("FD3S0194720"),
            hp: 380,
            torque: 290,
            mileage: 74000,
            status: String::from("Turbo Build"),
            service_history: Vec::new(),
        };
        car3.service_history.push(ServiceRecord {
            mileage: 70000,
            description: String::from("Apex Seals Rebuild"),
        });

        self.vehicles.push(car1);
        self.vehicles.push(car2);
        self.vehicles.push(car3);
    }
}

pub static GARAGE: Mutex<GarageDB> = Mutex::new(GarageDB::new());

/// Stores the 1-based index of the currently selected vehicle
pub static SELECTED_VEHICLE: Mutex<Option<usize>> = Mutex::new(None);

pub fn init() {
    if !garage_io::load_all_from_vfs() {
        GARAGE.lock().init_defaults();
        let _ = garage_io::save_all_to_vfs();
        crate::serial::print("NOV: Garage database initialized with defaults.\n");
    } else {
        crate::serial::print("NOV: Garage loaded from /garage/ profiles.\n");
    }
}

/// Diagnoses OBD-II trouble codes and returns description + recommendations
pub fn diagnose_code(code: &str) -> Option<(&'static str, &'static str)> {
    // Trim and convert code to uppercase for robust matching
    let mut code_upper = String::new();
    for c in code.chars() {
        code_upper.push(c.to_ascii_uppercase());
    }

    match code_upper.as_str() {
        "P0300" => Some((
            "Random/Multiple Cylinder Misfire Detected",
            "Inspect spark plugs, ignition coils, and fuel injectors."
        )),
        "P0420" => Some((
            "Catalyst System Efficiency Below Threshold (Bank 1)",
            "Inspect oxygen sensors and check for catalytic converter failure."
        )),
        "P0171" => Some((
            "System Too Lean (Bank 1)",
            "Check for vacuum leaks, clean Mass Air Flow (MAF) sensor, inspect fuel pump."
        )),
        "P0172" => Some((
            "System Too Rich (Bank 1)",
            "Inspect fuel injectors for leaks, check air filter, verify fuel pressure regulator."
        )),
        "P0101" => Some((
            "Mass Air Flow (MAF) Circuit Range/Performance",
            "Clean the MAF sensor wire or replace MAF sensor assembly."
        )),
        "P0130" => Some((
            "O2 Sensor Circuit Malfunction (Bank 1 Sensor 1)",
            "Replace the upstream O2 sensor, verify wiring harness integrity."
        )),
        "P0301" => Some((
            "Cylinder 1 Misfire Detected",
            "Swap coil pack with Cylinder 2 to diagnose if coil or plug is faulty."
        )),
        "P0302" => Some((
            "Cylinder 2 Misfire Detected",
            "Inspect spark plug electrode and verify coil pack connector."
        )),
        "P0303" => Some((
            "Cylinder 3 Misfire Detected",
            "Inspect spark plug and check compression in cylinder 3."
        )),
        "P0304" => Some((
            "Cylinder 4 Misfire Detected",
            "Check injector pulse and swap spark plug."
        )),
        "P0500" => Some((
            "Vehicle Speed Sensor Malfunction",
            "Replace the speed sensor on the transmission tail housing."
        )),
        "P0115" => Some((
            "Engine Coolant Temperature Circuit Malfunction",
            "Replace the ECT sensor or inspect radiator fan relays."
        )),
        "P0120" => Some((
            "Throttle Position Sensor Circuit Malfunction",
            "Inspect throttle body gear assembly and TPS wiring."
        )),
        _ => None
    }
}

/// Analyzes questions for keywords and returns assistant advice lines
pub fn ask_question(query: &str) -> Vec<String> {
    let mut query_lower = String::new();
    for c in query.chars() {
        query_lower.push(c.to_ascii_lowercase());
    }

    let mut response = Vec::new();

    if query_lower.contains("overheating") || query_lower.contains("coolant") || query_lower.contains("hot") {
        response.push(String::from("NOV: Pull over safely and shut down the engine immediately."));
        response.push(String::from("  Verify coolant level once cool. Inspect radiator fan and thermostat."));
    } else if query_lower.contains("smoke") {
        response.push(String::from("NOV: Check your exhaust smoke color:"));
        response.push(String::from("  - White: Coolant leak (likely blown head gasket)."));
        response.push(String::from("  - Blue: Burning oil (valve seals, piston rings, or turbo)."));
        response.push(String::from("  - Black: Running rich (verify MAF sensor or leaky injector)."));
    } else if query_lower.contains("battery") || query_lower.contains("crank") || query_lower.contains("start") {
        response.push(String::from("NOV: If the starter clicks or won't crank:"));
        response.push(String::from("  - Clean terminal corrosion and check for loose battery cables."));
        response.push(String::from("  - Measure battery voltage: normal resting voltage is ~12.6V."));
    } else if query_lower.contains("oil") || query_lower.contains("leak") {
        response.push(String::from("NOV: Check oil levels on dipstick. Common leak locations:"));
        response.push(String::from("  - Valve cover gaskets, oil pan gasket, oil filter housing, or main seals."));
        response.push(String::from("  - Note: Turbocharged builds should change oil every 3,000-5,000 miles."));
    } else if query_lower.contains("brake") || query_lower.contains("noise") || query_lower.contains("squeak") {
        response.push(String::from("NOV: Brake squealing typically indicates thin friction material."));
        response.push(String::from("  - Inspect pad thickness. Replace pads and resurface rotors if grinding."));
    } else if query_lower.contains("check engine") || query_lower.contains("cel") || query_lower.contains("light") {
        response.push(String::from("NOV: The check engine light means the ECU has stored a fault code."));
        response.push(String::from("  - Type 'nov diagnose <CODE>' (e.g. nov diagnose P0420) to scan."));
    } else if query_lower.contains("skyline") {
        response.push(String::from("NOV: Nissan Skyline GT-R R34 (RB26DETT Twin Turbo)."));
        response.push(String::from("  - Enthusiast tip: Factory ceramic exhaust wheels can shatter above 1.0 bar."));
        response.push(String::from("  - Watch oil pressure carefully; upgrade oil pump if tracking."));
    } else if query_lower.contains("supra") {
        response.push(String::from("NOV: Toyota Supra MK4 (2JZ-GTE Twin Turbo)."));
        response.push(String::from("  - Enthusiast tip: The iron block is legendary, but replace timing belts."));
        response.push(String::from("  - Upgraded coilpacks and fresh spark plugs are vital for high boost."));
    } else if query_lower.contains("rx-7") || query_lower.contains("rx7") || query_lower.contains("rotary") {
        response.push(String::from("NOV: Mazda RX-7 FD (13B-REW Sequential Twin-Rotor)."));
        response.push(String::from("  - Enthusiast tip: Rotaries eat spark plugs; replace them every 15,000 mi."));
        response.push(String::from("  - Premixing 2-stroke oil in gas helps lubricate apex seals."));
    } else if query_lower.contains("tune") || query_lower.contains("mods") || query_lower.contains("build") {
        response.push(String::from("NOV: Tuning requires balance. Upgrade brakes & suspension to match power."));
        response.push(String::from("  - Monitor Air-Fuel Ratios (AFR) under load. Aim for ~11.5 under boost."));
    } else {
        response.push(String::from("NOV: I'm ready to assist. Ask me about common engine issues like"));
        response.push(String::from("  'overheating', 'oil leaks', 'brake noise', or scan OBD-II codes."));
    }

    response
}

/// Generates upcoming service maintenance lines based on mileage
pub fn get_service_schedule(vehicle: &Vehicle) -> Vec<String> {
    let mut schedule = Vec::new();

    schedule.push(format!("NOV: Upcoming Service for {} {} {}:", vehicle.year, vehicle.make, vehicle.model));
    schedule.push(format!("  Current Mileage: {} miles", vehicle.mileage));

    // Calculate next oil change: every 5000 miles
    let next_oil = ((vehicle.mileage / 5000) + 1) * 5000;
    schedule.push(format!("  - Oil Change due at {} mi (in {} mi)", next_oil, next_oil - vehicle.mileage));

    // Calculate next spark plugs: every 30000 miles (except rotary RX-7 which is every 15000)
    let is_rotary = vehicle.model.contains("RX-7") || vehicle.model.contains("RX7") || vehicle.make == "Mazda";
    let spark_interval = if is_rotary { 15000 } else { 30000 };
    let next_sparks = ((vehicle.mileage / spark_interval) + 1) * spark_interval;
    schedule.push(format!("  - Spark Plugs due at {} mi (in {} mi)", next_sparks, next_sparks - vehicle.mileage));

    // Calculate next timing belt / transmission fluid: every 60000 miles
    let belt_interval = 60000;
    let next_belt = ((vehicle.mileage / belt_interval) + 1) * belt_interval;
    if vehicle.make == "Toyota" {
        schedule.push(format!("  - Timing Belt due at {} mi (in {} mi)", next_belt, next_belt - vehicle.mileage));
    } else {
        schedule.push(format!("  - Transmission Fluid due at {} mi (in {} mi)", next_belt, next_belt - vehicle.mileage));
    }

    // Coolant flush: every 40000 miles
    let next_coolant = ((vehicle.mileage / 40000) + 1) * 40000;
    schedule.push(format!("  - Coolant Flush due at {} mi (in {} mi)", next_coolant, next_coolant - vehicle.mileage));

    schedule
}
