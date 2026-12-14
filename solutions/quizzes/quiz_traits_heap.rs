// This quiz tests:
// - Traits, generics and dynamic dispatch
// - Heap types (Box, Vec, String, HashMap, Rc, RefCell)
// - Option and Result
//
// A smart home has devices in rooms. Implement:
//
// - The trait `Device` for `Lamp` and `Thermostat`:
//   - `name` returns the device's name.
//   - `power` returns the current power usage in watts: a lamp uses its
//     `watts` when it is on and 0 otherwise; a thermostat uses 1000 watts
//     while the current temperature is below the target, otherwise 0.
// - `add_device`: Adds a device to a room (creating the room if needed).
// - `total_power`: The total power of all devices in all rooms.
// - `room_power`: The power of one room, or `Err` with the message
//   "unknown room: <name>".
// - `find`: The first device with the given name in any room (`None` if
//   there is none).
//
// The house shares one `Rc<RefCell<u32>>` counter of how many devices were
// added. `add_device` must increase it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

trait Device {
    fn name(&self) -> &str;
    fn power(&self) -> u32;
}

struct Lamp {
    name: String,
    watts: u32,
    on: bool,
}

struct Thermostat {
    name: String,
    current: f64,
    target: f64,
}

struct House {
    rooms: HashMap<String, Vec<Box<dyn Device>>>,
    added: Rc<RefCell<u32>>,
}

impl Device for Lamp {
    fn name(&self) -> &str {
        &self.name
    }

    fn power(&self) -> u32 {
        if self.on { self.watts } else { 0 }
    }
}

impl Device for Thermostat {
    fn name(&self) -> &str {
        &self.name
    }

    fn power(&self) -> u32 {
        if self.current < self.target { 1000 } else { 0 }
    }
}

fn add_device(house: &mut House, room: &str, device: Box<dyn Device>) {
    house
        .rooms
        .entry(String::from(room))
        .or_default()
        .push(device);
    *house.added.borrow_mut() += 1;
}

fn devices_power(devices: &[Box<dyn Device>]) -> u32 {
    let mut total = 0;
    for device in devices {
        total += device.power();
    }
    total
}

fn total_power(house: &House) -> u32 {
    let mut total = 0;
    for devices in house.rooms.values() {
        total += devices_power(devices);
    }
    total
}

fn room_power(house: &House, room: &str) -> Result<u32, String> {
    match house.rooms.get(room) {
        Some(devices) => Ok(devices_power(devices)),
        None => Err(format!("unknown room: {room}")),
    }
}

fn find<'a>(house: &'a House, name: &str) -> Option<&'a dyn Device> {
    for devices in house.rooms.values() {
        for device in devices {
            if device.name() == name {
                return Some(device.as_ref());
            }
        }
    }
    None
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    fn house() -> House {
        let mut house = House {
            rooms: HashMap::new(),
            added: Rc::new(RefCell::new(0)),
        };
        add_device(
            &mut house,
            "kitchen",
            Box::new(Lamp {
                name: String::from("ceiling"),
                watts: 60,
                on: true,
            }),
        );
        add_device(
            &mut house,
            "kitchen",
            Box::new(Lamp {
                name: String::from("counter"),
                watts: 20,
                on: false,
            }),
        );
        add_device(
            &mut house,
            "bedroom",
            Box::new(Thermostat {
                name: String::from("heater"),
                current: 18.5,
                target: 21.0,
            }),
        );
        house
    }

    #[test]
    fn power() {
        let house = house();
        assert_eq!(total_power(&house), 1060);
        assert_eq!(room_power(&house, "kitchen"), Ok(60));
        assert_eq!(room_power(&house, "bedroom"), Ok(1000));
        assert_eq!(
            room_power(&house, "garage"),
            Err(String::from("unknown room: garage")),
        );
    }

    #[test]
    fn finding() {
        let house = house();
        let heater = find(&house, "heater").unwrap();
        assert_eq!(heater.power(), 1000);
        assert!(find(&house, "fridge").is_none());
    }

    #[test]
    fn counter() {
        let house = house();
        let shared = Rc::clone(&house.added);
        assert_eq!(*shared.borrow(), 3);
        let mut house = house;
        add_device(
            &mut house,
            "garage",
            Box::new(Thermostat {
                name: String::from("cooler"),
                current: 30.0,
                target: 25.0,
            }),
        );
        assert_eq!(*shared.borrow(), 4);
        assert_eq!(room_power(&house, "garage"), Ok(0));
    }
}
