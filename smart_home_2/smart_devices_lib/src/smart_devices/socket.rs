use super::smart_devices_trait::ReportDevice;

#[derive(Debug, Clone, PartialEq)]
pub struct SmartSocket {
    name: String,
    is_on: bool,
    current_power: u64,
}

impl SmartSocket {
    pub fn new(name: String, is_on: bool, current_power: u64) -> Self {
        Self {
            name,
            is_on,
            current_power,
        }
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn turn_off(&mut self) {
        self.is_on = false;
    }
    pub fn turn_on(&mut self) {
        self.is_on = true;
    }
    pub fn is_enabled(&self) -> bool {
        self.is_on
    }
    pub fn power(&self) -> u64 {
        if self.is_on { self.current_power } else { 0 }
    }
}

impl ReportDevice for SmartSocket {
    fn name(&self) -> &str {
        &self.name
    }
    fn print_status(&self) {
        println!(
            "Розетка {}: Статус: {}, Мощность: {} Вт",
            self.name,
            if self.is_enabled() {
                "Включена"
            } else {
                "Выключена"
            },
            self.power()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_on() {
        let socket = SmartSocket::new("Кухня".to_string(), true, 1500);
        assert_eq!(socket.name(), "Кухня");
        assert!(socket.is_enabled());
        assert_eq!(socket.power(), 1500);
    }

    #[test]
    fn test_new_off() {
        let socket = SmartSocket::new("Кухня".to_string(), false, 1500);
        assert_eq!(socket.name(), "Кухня");
        assert!(!socket.is_enabled());
        // Выключенная розетка отдаёт 0 Вт
        assert_eq!(socket.power(), 0);
    }

    #[test]
    fn test_name_getter() {
        let socket = SmartSocket::new("Спальня".to_string(), true, 100);
        assert_eq!(socket.name(), "Спальня");
    }

    #[test]
    fn test_turn_off() {
        let mut socket = SmartSocket::new("Кухня".to_string(), true, 1500);
        assert!(socket.is_enabled());
        socket.turn_off();
        assert!(!socket.is_enabled());
        assert_eq!(socket.power(), 0);
    }

    #[test]
    fn test_turn_on() {
        let mut socket = SmartSocket::new("Кухня".to_string(), false, 1500);
        assert!(!socket.is_enabled());
        socket.turn_on();
        assert!(socket.is_enabled());
        assert_eq!(socket.power(), 1500);
    }

    #[test]
    fn test_turn_off_when_already_off() {
        let mut socket = SmartSocket::new("Кухня".to_string(), false, 1500);
        socket.turn_off();
        assert!(!socket.is_enabled());
        assert_eq!(socket.power(), 0);
    }

    #[test]
    fn test_turn_on_when_already_on() {
        let mut socket = SmartSocket::new("Кухня".to_string(), true, 1500);
        socket.turn_on();
        assert!(socket.is_enabled());
        assert_eq!(socket.power(), 1500);
    }

    #[test]
    fn test_power_while_on() {
        let socket = SmartSocket::new("Кухня".to_string(), true, 2200);
        assert_eq!(socket.power(), 2200);
    }

    #[test]
    fn test_power_while_off() {
        let socket = SmartSocket::new("Кухня".to_string(), false, 2200);
        assert_eq!(socket.power(), 0);
    }

    #[test]
    fn test_power_zero_consumption() {
        let socket = SmartSocket::new("Кухня".to_string(), true, 0);
        assert_eq!(socket.power(), 0);
    }

    #[test]
    fn test_toggle_sequence() {
        let mut socket = SmartSocket::new("Кухня".to_string(), false, 1500);
        assert_eq!(socket.power(), 0);

        socket.turn_on();
        assert_eq!(socket.power(), 1500);

        socket.turn_off();
        assert_eq!(socket.power(), 0);

        socket.turn_on();
        assert_eq!(socket.power(), 1500);
    }

    #[test]
    fn test_trait_name() {
        let socket = SmartSocket::new("Ванная".to_string(), true, 100);
        let device: &dyn ReportDevice = &socket;
        assert_eq!(device.name(), "Ванная");
    }

    #[test]
    fn test_print_status_on() {
        let socket = SmartSocket::new("Кухня".to_string(), true, 1500);
        // Проверяем, что метод не паникует
        socket.print_status();
    }

    #[test]
    fn test_print_status_off() {
        let socket = SmartSocket::new("Кухня".to_string(), false, 1500);
        socket.print_status();
    }

    #[test]
    fn test_clone() {
        let socket = SmartSocket::new("Кухня".to_string(), true, 1500);
        let cloned = socket.clone();
        assert_eq!(socket, cloned);
    }

    #[test]
    fn test_partial_eq() {
        let s1 = SmartSocket::new("Кухня".to_string(), true, 1500);
        let s2 = SmartSocket::new("Кухня".to_string(), true, 1500);
        let s3 = SmartSocket::new("Кухня".to_string(), false, 1500);
        let s4 = SmartSocket::new("Кухня".to_string(), true, 2000);
        let s5 = SmartSocket::new("Зал".to_string(), true, 1500);

        assert_eq!(s1, s2);
        assert_ne!(s1, s3);
        assert_ne!(s1, s4);
        assert_ne!(s1, s5);
    }

    #[test]
    fn test_debug() {
        let socket = SmartSocket::new("Кухня".to_string(), true, 1500);
        let debug_str = format!("{:?}", socket);
        assert!(debug_str.contains("SmartSocket"));
        assert!(debug_str.contains("Кухня"));
        assert!(debug_str.contains("1500"));
    }
}
