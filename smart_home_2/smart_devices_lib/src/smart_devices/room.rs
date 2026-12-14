use super::smart_devices_mod::SmartDevice;
use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Room {
    pub name: String,
    pub devices: HashMap<String, SmartDevice>,
}

impl Room {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            devices: HashMap::new(),
        }
    }

    pub fn add_device(
        &mut self,
        name: impl Into<String>,
        devices: impl Into<SmartDevice>,
    ) -> Option<SmartDevice> {
        self.devices.insert(name.into(), devices.into())
    }

    pub fn remove_device(&mut self, name: &str) -> Option<SmartDevice> {
        self.devices.remove(name)
    }
    pub fn device(&self, name: &str) -> Option<&SmartDevice> {
        self.devices.get(name)
    }

    pub fn device_mut(&mut self, name: &str) -> Option<&mut SmartDevice> {
        self.devices.get_mut(name)
    }

    pub fn print_report(&self) -> String {
        let devices_json: Vec<String> = self
            .devices
            .iter()
            .map(|(name, device)| match device {
                SmartDevice::Thermometer(t) => format!(
                    "    {{\n      \"Устройство\": {:?},\n      \"Термометр\": {:?},\n      \"Температура\": \"{}°C\"\n    }}",
                    name,
                    t.name(),
                    t.temperature()
                ),
                SmartDevice::Socket(s) => {
                    let status = if s.is_enabled() { "Включена" } else { "Выключена" };
                    format!(
                        "    {{\n      \"Устройство\": {:?},\n      \"Розетка\": {:?},\n      \"Статус\": \"{}\",\n      \"Мощность\": \"{}Вт\"\n    }}",
                        name,
                        s.name(),
                        status,
                        s.power()
                    )
                }
            })
            .collect();

        if devices_json.is_empty() {
            format!(
                "{{\n  \"Комната\": {:?},\n  \"Устройства\": []\n}}",
                self.name
            )
        } else {
            format!(
                "{{\n  \"Комната\": {:?},\n  \"Устройства\": [\n{}\n  ]\n}}",
                self.name,
                devices_json.join(",\n")
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::smart_devices::smart_devices_mod::SmartDevice;
    use crate::smart_devices::smart_devices_trait::ReportDevice;
    use crate::smart_devices::socket::SmartSocket;
    use crate::smart_devices::thermometer::SmartThermometer;

    fn thermometer(name: &str, temp: i64) -> SmartThermometer {
        SmartThermometer::new(name.to_string(), temp)
    }

    fn socket(name: &str, is_on: bool, power: u64) -> SmartSocket {
        SmartSocket::new(name.to_string(), is_on, power)
    }

    #[test]
    fn test_new() {
        let room = Room::new("Кухня");
        assert_eq!(room.name, "Кухня");
        assert!(room.devices.is_empty());
    }

    #[test]
    fn test_new_with_string() {
        let room = Room::new(String::from("Зал"));
        assert_eq!(room.name, "Зал");
        assert!(room.devices.is_empty());
    }

    #[test]
    fn test_default() {
        let room = Room::default();
        assert_eq!(room.name, "");
        assert!(room.devices.is_empty());
    }

    #[test]
    fn test_add_thermometer() {
        let mut room = Room::new("Кухня");
        let prev = room.add_device("Термометр 1", thermometer("Т1", 22));
        assert!(prev.is_none());
        assert_eq!(room.devices.len(), 1);
        assert!(room.device("Термометр 1").is_some());
    }

    #[test]
    fn test_add_socket() {
        let mut room = Room::new("Кухня");
        let prev = room.add_device("Розетка 1", socket("Р1", true, 1500));
        assert!(prev.is_none());
        assert_eq!(room.devices.len(), 1);
        assert!(room.device("Розетка 1").is_some());
    }

    #[test]
    fn test_add_device_returns_previous_on_overwrite() {
        let mut room = Room::new("Кухня");
        room.add_device("Датчик", thermometer("Т1", 22));
        let prev = room.add_device("Датчик", thermometer("Т2", 25));
        assert!(prev.is_some());
        assert_eq!(room.devices.len(), 1);
        // Проверяем, что устройство заменено
        match room.device("Датчик").unwrap() {
            SmartDevice::Thermometer(t) => assert_eq!(t.name(), "Т2"),
            _ => panic!("Ожидался термометр"),
        }
    }

    #[test]
    fn test_remove_device_existing() {
        let mut room = Room::new("Кухня");
        room.add_device("Термометр 1", thermometer("Т1", 22));
        let removed = room.remove_device("Термометр 1");
        assert!(removed.is_some());
        assert!(room.devices.is_empty());
        assert!(room.device("Термометр 1").is_none());
    }

    #[test]
    fn test_remove_device_missing() {
        let mut room = Room::new("Кухня");
        let removed = room.remove_device("Несуществующее");
        assert!(removed.is_none());
    }

    #[test]
    fn test_device_getter() {
        let mut room = Room::new("Кухня");
        room.add_device("Термометр 1", thermometer("Т1", 22));
        let device = room.device("Термометр 1").unwrap();
        assert_eq!(device.name(), "Т1");
    }

    #[test]
    fn test_device_getter_missing() {
        let room = Room::new("Кухня");
        assert!(room.device("Нет такого").is_none());
    }

    #[test]
    fn test_device_mut() {
        let mut room = Room::new("Кухня");
        room.add_device("Термометр 1", thermometer("Т1", 22));
        if let Some(SmartDevice::Thermometer(t)) = room.device_mut("Термометр 1") {
            t.set_temperature(30);
        } else {
            panic!("Ожидался термометр");
        }
        match room.device("Термометр 1").unwrap() {
            SmartDevice::Thermometer(t) => assert_eq!(t.temperature(), 30),
            _ => panic!("Ожидался термометр"),
        }
    }

    #[test]
    fn test_device_mut_socket_turn_off() {
        let mut room = Room::new("Кухня");
        room.add_device("Розетка 1", socket("Р1", true, 1500));
        if let Some(SmartDevice::Socket(s)) = room.device_mut("Розетка 1") {
            s.turn_off();
        } else {
            panic!("Ожидалась розетка");
        }
        match room.device("Розетка 1").unwrap() {
            SmartDevice::Socket(s) => assert!(!s.is_enabled()),
            _ => panic!("Ожидалась розетка"),
        }
    }

    #[test]
    fn test_device_mut_missing() {
        let mut room = Room::new("Кухня");
        assert!(room.device_mut("Нет такого").is_none());
    }

    #[test]
    fn test_print_report_empty() {
        let room = Room::new("Кухня");
        let report = room.print_report();
        assert!(report.contains("\"Комната\": \"Кухня\""));
        assert!(report.contains("\"Устройства\": []"));
    }

    #[test]
    fn test_print_report_with_thermometer() {
        let mut room = Room::new("Кухня");
        room.add_device("Термометр 1", thermometer("Т1", 22));
        let report = room.print_report();

        assert!(report.contains("\"Комната\": \"Кухня\""));
        assert!(report.contains("\"Устройство\": \"Термометр 1\""));
        assert!(report.contains("\"Термометр\": \"Т1\""));
        assert!(report.contains("\"Температура\": \"22°C\""));
    }

    #[test]
    fn test_print_report_with_socket_on() {
        let mut room = Room::new("Кухня");
        room.add_device("Розетка 1", socket("Р1", true, 1500));
        let report = room.print_report();

        assert!(report.contains("\"Устройство\": \"Розетка 1\""));
        assert!(report.contains("\"Розетка\": \"Р1\""));
        assert!(report.contains("\"Статус\": \"Включена\""));
        assert!(report.contains("\"Мощность\": \"1500Вт\""));
    }

    #[test]
    fn test_print_report_with_socket_off() {
        let mut room = Room::new("Кухня");
        room.add_device("Розетка 1", socket("Р1", false, 1500));
        let report = room.print_report();

        assert!(report.contains("\"Статус\": \"Выключена\""));
        assert!(report.contains("\"Мощность\": \"0Вт\""));
    }

    #[test]
    fn test_print_report_with_multiple_devices() {
        let mut room = Room::new("Кухня");
        room.add_device("Термометр 1", thermometer("Т1", 22));
        room.add_device("Розетка 1", socket("Р1", true, 1500));
        let report = room.print_report();

        assert!(report.contains("\"Комната\": \"Кухня\""));
        assert!(report.contains("\"Термометр\": \"Т1\""));
        assert!(report.contains("\"Розетка\": \"Р1\""));
        assert!(report.contains("\"Температура\": \"22°C\""));
        assert!(report.contains("\"Статус\": \"Включена\""));
    }

    #[test]
    fn test_clone() {
        let mut room = Room::new("Кухня");
        room.add_device("Термометр 1", thermometer("Т1", 22));
        let cloned = room.clone();
        assert_eq!(room, cloned);
    }

    #[test]
    fn test_partial_eq() {
        let mut r1 = Room::new("Кухня");
        r1.add_device("Термометр 1", thermometer("Т1", 22));

        let mut r2 = Room::new("Кухня");
        r2.add_device("Термометр 1", thermometer("Т1", 22));

        let mut r3 = Room::new("Зал");
        r3.add_device("Термометр 1", thermometer("Т1", 22));

        assert_eq!(r1, r2);
        assert_ne!(r1, r3);
    }

    #[test]
    fn test_debug() {
        let room = Room::new("Кухня");
        let debug_str = format!("{:?}", room);
        assert!(debug_str.contains("Room"));
        assert!(debug_str.contains("Кухня"));
    }
}
