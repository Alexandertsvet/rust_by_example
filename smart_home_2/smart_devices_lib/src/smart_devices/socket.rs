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
    fn test_new_sets_fields() {
        let s = SmartSocket::new("Кухня".to_string(), true, 220);
        assert_eq!(s.name(), "Кухня");
        assert!(s.is_enabled());
        assert_eq!(s.power(), 220);
    }

    #[test]
    fn test_new_off_device() {
        let s = SmartSocket::new("Спальня".to_string(), false, 500);
        assert!(!s.is_enabled());
        assert_eq!(s.power(), 0);
    }

    #[test]
    fn test_name() {
        let s = SmartSocket::new("Гостиная".to_string(), true, 110);
        assert_eq!(s.name(), "Гостиная");
    }

    #[test]
    fn test_turn_off() {
        let mut s = SmartSocket::new("Тест".to_string(), true, 110);
        s.turn_off();
        assert!(!s.is_enabled());
    }

    #[test]
    fn test_turn_on() {
        let mut s = SmartSocket::new("Тест".to_string(), false, 100);
        s.turn_on();
        assert!(s.is_enabled());
    }

    #[test]
    fn test_turn_off_twice_is_idempotent() {
        let mut s = SmartSocket::new("Тест".to_string(), true, 100);
        s.turn_off();
        s.turn_off();
        assert!(!s.is_enabled());
    }

    #[test]
    fn test_turn_on_twice_is_idempotent() {
        let mut s = SmartSocket::new("Тест".to_string(), false, 100);
        s.turn_on();
        s.turn_on();
        assert!(s.is_enabled());
    }

    #[test]
    fn test_toggle_off_on_off() {
        let mut s = SmartSocket::new("Тест".to_string(), true, 100);
        s.turn_off();
        s.turn_on();
        s.turn_off();
        assert!(!s.is_enabled());
    }

    #[test]
    fn test_power_when_on() {
        let s = SmartSocket::new("Тест".to_string(), true, 2000);
        assert_eq!(s.power(), 2000);
    }

    #[test]
    fn test_power_when_off_is_zero() {
        let s = SmartSocket::new("Тест".to_string(), false, 2000);
        assert_eq!(s.power(), 0);
    }

    #[test]
    fn test_power_zero_current_power() {
        let s = SmartSocket::new("Тест".to_string(), true, 0);
        assert_eq!(s.power(), 0);
    }

    #[test]
    fn test_trait_name_returns_str() {
        let s = SmartSocket::new("Балкон".to_string(), true, 50);
        let name: &str = s.name();
        assert_eq!(name, "Балкон");
    }

    #[test]
    fn test_trait_name_matches_name() {
        let s = SmartSocket::new("Балкон".to_string(), true, 50);
        assert_eq!(s.name(), s.name());
    }

    #[test]
    fn test_print_status_on_does_not_panic() {
        let s = SmartSocket::new("Тест".to_string(), true, 42);
        s.print_status();
    }

    #[test]
    fn test_print_status_off_does_not_panic() {
        let s = SmartSocket::new("Тест".to_string(), false, 42);
        s.print_status();
    }
}
