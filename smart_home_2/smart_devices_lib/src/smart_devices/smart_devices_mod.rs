use super::smart_devices_trait::ReportDevice;
use super::socket::SmartSocket;
use super::thermometer::SmartThermometer;

#[derive(Debug, Clone, PartialEq)]
pub enum SmartDevice {
    Thermometer(SmartThermometer),
    Socket(SmartSocket),
}

impl From<SmartThermometer> for SmartDevice {
    fn from(t: SmartThermometer) -> Self {
        SmartDevice::Thermometer(t)
    }
}

impl From<SmartSocket> for SmartDevice {
    fn from(s: SmartSocket) -> Self {
        SmartDevice::Socket(s)
    }
}

impl ReportDevice for SmartDevice {
    fn name(&self) -> &str {
        match self {
            SmartDevice::Thermometer(t) => t.name(),
            SmartDevice::Socket(s) => s.name(),
        }
    }
    fn print_status(&self) {
        match self {
            SmartDevice::Thermometer(t) => t.print_status(),
            SmartDevice::Socket(s) => s.print_status(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thermometer(name: &str, temp: i64) -> SmartThermometer {
        SmartThermometer::new(name.to_string(), temp)
    }

    fn socket(name: &str, is_on: bool, power: u64) -> SmartSocket {
        SmartSocket::new(name.to_string(), is_on, power)
    }

    #[test]
    fn test_from_thermometer() {
        let t = thermometer("Кухня", 22);
        let device: SmartDevice = t.clone().into();
        assert_eq!(device, SmartDevice::Thermometer(t));
    }

    #[test]
    fn test_from_socket() {
        let s = socket("Кухня", true, 1500);
        let device: SmartDevice = s.clone().into();
        assert_eq!(device, SmartDevice::Socket(s));
    }

    #[test]
    fn test_into_thermometer_variant() {
        let device: SmartDevice = thermometer("Спальня", 18).into();
        match device {
            SmartDevice::Thermometer(t) => {
                assert_eq!(t.name(), "Спальня");
                assert_eq!(t.temperature(), 18);
            }
            SmartDevice::Socket(_) => panic!("Ожидался вариант Thermometer"),
        }
    }

    #[test]
    fn test_into_socket_variant() {
        let device: SmartDevice = socket("Зал", true, 200).into();
        match device {
            SmartDevice::Socket(s) => {
                assert_eq!(s.name(), "Зал");
                assert!(s.is_enabled());
                assert_eq!(s.power(), 200);
            }
            SmartDevice::Thermometer(_) => panic!("Ожидался вариант Socket"),
        }
    }

    #[test]
    fn test_name_thermometer() {
        let device: SmartDevice = thermometer("Кухня", 22).into();
        assert_eq!(device.name(), "Кухня");
    }

    #[test]
    fn test_name_socket() {
        let device: SmartDevice = socket("Ванная", true, 100).into();
        assert_eq!(device.name(), "Ванная");
    }

    #[test]
    fn test_name_via_trait_object() {
        let devices: Vec<Box<dyn ReportDevice>> = vec![
            Box::new(SmartDevice::from(thermometer("Кухня", 22))),
            Box::new(SmartDevice::from(socket("Зал", true, 1500))),
        ];
        let names: Vec<&str> = devices.iter().map(|d| d.name()).collect();
        assert_eq!(names, vec!["Кухня", "Зал"]);
    }

    #[test]
    fn test_print_status_thermometer() {
        let device: SmartDevice = thermometer("Кухня", 22).into();
        // Проверяем, что делегирование не паникует
        device.print_status();
    }

    #[test]
    fn test_print_status_socket() {
        let device: SmartDevice = socket("Кухня", true, 1500).into();
        device.print_status();
    }

    #[test]
    fn test_clone() {
        let device: SmartDevice = thermometer("Кухня", 22).into();
        let cloned = device.clone();
        assert_eq!(device, cloned);

        let device: SmartDevice = socket("Зал", false, 500).into();
        let cloned = device.clone();
        assert_eq!(device, cloned);
    }

    #[test]
    fn test_partial_eq_same_variant() {
        let d1: SmartDevice = thermometer("Кухня", 22).into();
        let d2: SmartDevice = thermometer("Кухня", 22).into();
        let d3: SmartDevice = thermometer("Кухня", 23).into();

        assert_eq!(d1, d2);
        assert_ne!(d1, d3);
    }

    #[test]
    fn test_partial_eq_different_variants() {
        // Даже при одинаковом имени варианты не равны
        let t: SmartDevice = thermometer("Кухня", 22).into();
        let s: SmartDevice = socket("Кухня", true, 1500).into();
        assert_ne!(t, s);
    }

    #[test]
    fn test_partial_eq_socket() {
        let s1: SmartDevice = socket("Зал", true, 1500).into();
        let s2: SmartDevice = socket("Зал", true, 1500).into();
        let s3: SmartDevice = socket("Зал", false, 1500).into();

        assert_eq!(s1, s2);
        assert_ne!(s1, s3);
    }

    #[test]
    fn test_debug_thermometer() {
        let device: SmartDevice = thermometer("Кухня", 22).into();
        let debug_str = format!("{:?}", device);
        assert!(debug_str.contains("Thermometer"));
        assert!(debug_str.contains("Кухня"));
    }

    #[test]
    fn test_debug_socket() {
        let device: SmartDevice = socket("Зал", true, 1500).into();
        let debug_str = format!("{:?}", device);
        assert!(debug_str.contains("Socket"));
        assert!(debug_str.contains("Зал"));
    }

    #[test]
    fn test_collection_of_devices() {
        let devices: Vec<SmartDevice> = vec![
            thermometer("Кухня", 22).into(),
            socket("Зал", true, 1500).into(),
            thermometer("Спальня", 18).into(),
            socket("Ванная", false, 0).into(),
        ];

        assert_eq!(devices.len(), 4);
        assert_eq!(devices[0].name(), "Кухня");
        assert_eq!(devices[1].name(), "Зал");
        assert_eq!(devices[2].name(), "Спальня");
        assert_eq!(devices[3].name(), "Ванная");

        for device in &devices {
            device.print_status();
        }
    }
}
