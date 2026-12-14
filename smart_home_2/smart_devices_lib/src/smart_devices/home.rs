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
