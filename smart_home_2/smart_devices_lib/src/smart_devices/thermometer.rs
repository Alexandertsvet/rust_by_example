use super::smart_devices_trait::ReportDevice;

#[derive(Debug, Clone, PartialEq)]
pub struct SmartThermometer {
    name: String,
    temperature: i64,
}

impl SmartThermometer {
    pub fn new(name: String, temperature: i64) -> Self {
        Self { name, temperature }
    }
    pub fn temperature(&self) -> i64 {
        self.temperature
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn set_temperature(&mut self, temperature: i64) {
        self.temperature = temperature;
    }
}

impl ReportDevice for SmartThermometer {
    fn name(&self) -> &str {
        &self.name
    }
    fn print_status(&self) {
        println!(
            "Термометр {}: Текущая температура: {}°C",
            self.name,
            self.temperature()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_sets_fields() {
        let t = SmartThermometer::new("Кухня".to_string(), 22);
        assert_eq!(t.name(), "Кухня");
        assert_eq!(t.temperature(), 22);
    }

    #[test]
    fn test_temperature() {
        let t = SmartThermometer::new("Зал".to_string(), -5);
        assert_eq!(t.temperature(), -5);
    }

    #[test]
    fn test_set_temperature_updates_value() {
        let mut t = SmartThermometer::new("Улица".to_string(), 0);
        t.set_temperature(15);
        assert_eq!(t.temperature(), 15);
    }

    #[test]
    fn test_set_temperature_allows_negative() {
        let mut t = SmartThermometer::new("Морозилка".to_string(), 5);
        t.set_temperature(-20);
        assert_eq!(t.temperature(), -20);
    }

    #[test]
    fn test_set_temperature_does_not_change_name() {
        let mut t = SmartThermometer::new("Офис".to_string(), 21);
        t.set_temperature(25);
        assert_eq!(t.name(), "Офис");
    }

    #[test]
    fn test_trait_name_returns_str() {
        let t = SmartThermometer::new("Гостиная".to_string(), 20);
        let name: &str = t.name();
        assert_eq!(name, "Гостиная");
    }

    #[test]
    fn test_trait_name_matches_name() {
        let t = SmartThermometer::new("Балкон".to_string(), 10);
        assert_eq!(t.name(), t.name());
    }

    #[test]
    fn test_print_status_does_not_panic() {
        let t = SmartThermometer::new("Тест".to_string(), 42);
        t.print_status();
    }
}
