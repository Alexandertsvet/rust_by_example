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
