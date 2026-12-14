use super::room::Room;
use super::smart_devices_mod::SmartDevice;
use std::collections::HashMap;
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SmartHomeError {
    RoomNotFound(String),
    DeviceNotFound { room: String, device: String },
}

impl fmt::Display for SmartHomeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SmartHomeError::RoomNotFound(room) => {
                write!(f, "Комната '{}' не найдена в умном доме", room)
            }
            SmartHomeError::DeviceNotFound { room, device } => {
                write!(f, "Устройство '{}' не найдено в комнате '{}'", device, room)
            }
        }
    }
}

impl Error for SmartHomeError {}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SmartHome {
    pub name: String,
    pub rooms: HashMap<String, Room>,
}

impl SmartHome {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            rooms: HashMap::new(),
        }
    }
    pub fn room(&self, name: &str) -> Option<&Room> {
        self.rooms.get(name)
    }
    pub fn room_mut(&mut self, name: &str) -> Option<&mut Room> {
        self.rooms.get_mut(name)
    }
    pub fn add_room(&mut self, name: impl Into<String>, room: Room) -> Option<Room> {
        self.rooms.insert(name.into(), room)
    }
    pub fn remove_room(&mut self, name: &str) -> Option<Room> {
        self.rooms.remove(name)
    }

    pub fn device(
        &self,
        room_name: &str,
        device_name: &str,
    ) -> Result<&SmartDevice, SmartHomeError> {
        let room = self
            .room(room_name)
            .ok_or_else(|| SmartHomeError::RoomNotFound(room_name.to_string()))?;

        room.device(device_name)
            .ok_or_else(|| SmartHomeError::DeviceNotFound {
                room: room_name.to_string(),
                device: device_name.to_string(),
            })
    }
    pub fn device_mut(
        &mut self,
        room_name: &str,
        device_name: &str,
    ) -> Result<&mut SmartDevice, SmartHomeError> {
        let room = self
            .room_mut(room_name)
            .ok_or_else(|| SmartHomeError::RoomNotFound(room_name.to_string()))?;

        room.device_mut(device_name)
            .ok_or_else(|| SmartHomeError::DeviceNotFound {
                room: room_name.to_string(),
                device: device_name.to_string(),
            })
    }

    pub fn print_report(&self) -> String {
        let rooms_reports: Vec<String> = self
            .rooms
            .values()
            .map(|room| room.print_report())
            .collect();

        if rooms_reports.is_empty() {
            format!(
                "{{\n  \"УМНЫЙ ДОМ\": {:?},\n  \"Комнаты\": []\n}}",
                self.name
            )
        } else {
            format!(
                "{{\n  \"УМНЫЙ ДОМ\": {:?},\n  \"Комнаты\": [\n{}\n  ]\n}}",
                self.name,
                rooms_reports.join(",\n")
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::smart_devices::room::Room;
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

    fn room_with_thermometer(room_name: &str, dev_name: &str, dev_id: &str, temp: i64) -> Room {
        let mut room = Room::new(room_name);
        room.add_device(dev_name, thermometer(dev_id, temp));
        room
    }

    // ---------- SmartHomeError ----------

    #[test]
    fn test_error_room_not_found_display() {
        let err = SmartHomeError::RoomNotFound("Кухня".to_string());
        assert_eq!(err.to_string(), "Комната 'Кухня' не найдена в умном доме");
    }

    #[test]
    fn test_error_device_not_found_display() {
        let err = SmartHomeError::DeviceNotFound {
            room: "Кухня".to_string(),
            device: "Термометр 1".to_string(),
        };
        assert_eq!(
            err.to_string(),
            "Устройство 'Термометр 1' не найдено в комнате 'Кухня'"
        );
    }

    #[test]
    fn test_error_implements_std_error() {
        let err: Box<dyn Error> = Box::new(SmartHomeError::RoomNotFound("Зал".to_string()));
        assert!(err.to_string().contains("Зал"));
    }

    #[test]
    fn test_error_eq() {
        let e1 = SmartHomeError::RoomNotFound("Кухня".to_string());
        let e2 = SmartHomeError::RoomNotFound("Кухня".to_string());
        let e3 = SmartHomeError::RoomNotFound("Зал".to_string());
        assert_eq!(e1, e2);
        assert_ne!(e1, e3);
    }

    #[test]
    fn test_error_debug() {
        let err = SmartHomeError::DeviceNotFound {
            room: "Кухня".to_string(),
            device: "Розетка 1".to_string(),
        };
        let debug_str = format!("{:?}", err);
        assert!(debug_str.contains("DeviceNotFound"));
        assert!(debug_str.contains("Кухня"));
        assert!(debug_str.contains("Розетка 1"));
    }

    // ---------- SmartHome: конструктор и комнаты ----------

    #[test]
    fn test_new() {
        let home = SmartHome::new("Мой дом");
        assert_eq!(home.name, "Мой дом");
        assert!(home.rooms.is_empty());
    }

    #[test]
    fn test_new_with_string() {
        let home = SmartHome::new(String::from("Дача"));
        assert_eq!(home.name, "Дача");
    }

    #[test]
    fn test_default() {
        let home = SmartHome::default();
        assert_eq!(home.name, "");
        assert!(home.rooms.is_empty());
    }

    #[test]
    fn test_add_room() {
        let mut home = SmartHome::new("Дом");
        let prev = home.add_room("Кухня", Room::new("Кухня"));
        assert!(prev.is_none());
        assert_eq!(home.rooms.len(), 1);
        assert!(home.room("Кухня").is_some());
    }

    #[test]
    fn test_add_room_overwrite_returns_previous() {
        let mut home = SmartHome::new("Дом");
        home.add_room("Кухня", Room::new("Кухня"));
        let prev = home.add_room("Кухня", Room::new("Новая кухня"));
        assert!(prev.is_some());
        assert_eq!(home.rooms.len(), 1);
        assert_eq!(home.room("Кухня").unwrap().name, "Новая кухня");
    }

    #[test]
    fn test_remove_room_existing() {
        let mut home = SmartHome::new("Дом");
        home.add_room("Кухня", Room::new("Кухня"));
        let removed = home.remove_room("Кухня");
        assert!(removed.is_some());
        assert!(home.rooms.is_empty());
        assert!(home.room("Кухня").is_none());
    }

    #[test]
    fn test_remove_room_missing() {
        let mut home = SmartHome::new("Дом");
        assert!(home.remove_room("Нет такой").is_none());
    }

    #[test]
    fn test_room_getter() {
        let mut home = SmartHome::new("Дом");
        home.add_room("Зал", Room::new("Зал"));
        assert_eq!(home.room("Зал").unwrap().name, "Зал");
        assert!(home.room("Нет такой").is_none());
    }

    #[test]
    fn test_room_mut() {
        let mut home = SmartHome::new("Дом");
        home.add_room("Зал", Room::new("Зал"));
        if let Some(room) = home.room_mut("Зал") {
            room.add_device("Термометр 1", thermometer("Т1", 22));
        } else {
            panic!("Ожидалась комната Зал");
        }
        assert!(home.room("Зал").unwrap().device("Термометр 1").is_some());
    }

    #[test]
    fn test_room_mut_missing() {
        let mut home = SmartHome::new("Дом");
        assert!(home.room_mut("Нет такой").is_none());
    }

    // ---------- SmartHome: device / device_mut ----------

    #[test]
    fn test_device_ok() {
        let mut home = SmartHome::new("Дом");
        home.add_room(
            "Кухня",
            room_with_thermometer("Кухня", "Термометр 1", "Т1", 22),
        );
        let device = home.device("Кухня", "Термометр 1").unwrap();
        assert_eq!(device.name(), "Т1");
    }

    #[test]
    fn test_device_room_not_found() {
        let home = SmartHome::new("Дом");
        let err = home.device("Кухня", "Термометр 1").unwrap_err();
        assert_eq!(err, SmartHomeError::RoomNotFound("Кухня".to_string()));
    }

    #[test]
    fn test_device_device_not_found() {
        let mut home = SmartHome::new("Дом");
        home.add_room("Кухня", Room::new("Кухня"));
        let err = home.device("Кухня", "Термометр 1").unwrap_err();
        assert_eq!(
            err,
            SmartHomeError::DeviceNotFound {
                room: "Кухня".to_string(),
                device: "Термометр 1".to_string(),
            }
        );
    }

    #[test]
    fn test_device_mut_ok() {
        let mut home = SmartHome::new("Дом");
        home.add_room(
            "Кухня",
            room_with_thermometer("Кухня", "Термометр 1", "Т1", 22),
        );

        if let Ok(SmartDevice::Thermometer(t)) = home.device_mut("Кухня", "Термометр 1")
        {
            t.set_temperature(30);
        } else {
            panic!("Ожидался термометр");
        }

        match home.device("Кухня", "Термометр 1").unwrap() {
            SmartDevice::Thermometer(t) => assert_eq!(t.temperature(), 30),
            _ => panic!("Ожидался термометр"),
        }
    }

    #[test]
    fn test_device_mut_room_not_found() {
        let mut home = SmartHome::new("Дом");
        let err = home.device_mut("Кухня", "Термометр 1").unwrap_err();
        assert_eq!(err, SmartHomeError::RoomNotFound("Кухня".to_string()));
    }

    #[test]
    fn test_device_mut_device_not_found() {
        let mut home = SmartHome::new("Дом");
        home.add_room("Кухня", Room::new("Кухня"));
        let err = home.device_mut("Кухня", "Термометр 1").unwrap_err();
        assert_eq!(
            err,
            SmartHomeError::DeviceNotFound {
                room: "Кухня".to_string(),
                device: "Термометр 1".to_string(),
            }
        );
    }

    // ---------- SmartHome: print_report ----------

    #[test]
    fn test_print_report_empty() {
        let home = SmartHome::new("Мой дом");
        let report = home.print_report();
        assert!(report.contains("\"УМНЫЙ ДОМ\": \"Мой дом\""));
        assert!(report.contains("\"Комнаты\": []"));
    }

    #[test]
    fn test_print_report_with_one_room() {
        let mut home = SmartHome::new("Мой дом");
        home.add_room(
            "Кухня",
            room_with_thermometer("Кухня", "Термометр 1", "Т1", 22),
        );
        let report = home.print_report();

        assert!(report.contains("\"УМНЫЙ ДОМ\": \"Мой дом\""));
        assert!(report.contains("\"Комната\": \"Кухня\""));
        assert!(report.contains("\"Термометр\": \"Т1\""));
        assert!(report.contains("\"Температура\": \"22°C\""));
    }

    #[test]
    fn test_print_report_with_multiple_rooms() {
        let mut home = SmartHome::new("Мой дом");

        let mut kitchen = Room::new("Кухня");
        kitchen.add_device("Термометр 1", thermometer("Т1", 22));
        kitchen.add_device("Розетка 1", socket("Р1", true, 1500));

        let mut living = Room::new("Зал");
        living.add_device("Розетка 2", socket("Р2", false, 500));

        home.add_room("Кухня", kitchen);
        home.add_room("Зал", living);

        let report = home.print_report();

        assert!(report.contains("\"Комната\": \"Кухня\""));
        assert!(report.contains("\"Комната\": \"Зал\""));
        assert!(report.contains("\"Термометр\": \"Т1\""));
        assert!(report.contains("\"Розетка\": \"Р1\""));
        assert!(report.contains("\"Розетка\": \"Р2\""));
        assert!(report.contains("\"Статус\": \"Включена\""));
        assert!(report.contains("\"Статус\": \"Выключена\""));
    }

    // ---------- Производные трейты ----------

    #[test]
    fn test_clone() {
        let mut home = SmartHome::new("Дом");
        home.add_room(
            "Кухня",
            room_with_thermometer("Кухня", "Термометр 1", "Т1", 22),
        );
        let cloned = home.clone();
        assert_eq!(home, cloned);
    }

    #[test]
    fn test_partial_eq() {
        let mut h1 = SmartHome::new("Дом");
        h1.add_room("Кухня", Room::new("Кухня"));

        let mut h2 = SmartHome::new("Дом");
        h2.add_room("Кухня", Room::new("Кухня"));

        let mut h3 = SmartHome::new("Дача");
        h3.add_room("Кухня", Room::new("Кухня"));

        assert_eq!(h1, h2);
        assert_ne!(h1, h3);
    }

    #[test]
    fn test_debug() {
        let home = SmartHome::new("Дом");
        let debug_str = format!("{:?}", home);
        assert!(debug_str.contains("SmartHome"));
        assert!(debug_str.contains("Дом"));
    }
}
