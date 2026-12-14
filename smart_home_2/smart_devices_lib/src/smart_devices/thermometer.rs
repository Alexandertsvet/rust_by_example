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
    fn test_new() {
        let thermometer = SmartThermometer::new("Кухня".to_string(), 22);
        assert_eq!(thermometer.name(), "Кухня");
        assert_eq!(thermometer.temperature(), 22);
    }

    #[test]
    fn test_name_getter() {
        let thermometer = SmartThermometer::new("Спальня".to_string(), 18);
        assert_eq!(thermometer.name(), "Спальня");
    }

    #[test]
    fn test_temperature_getter() {
        let thermometer = SmartThermometer::new("Зал".to_string(), 25);
        assert_eq!(thermometer.temperature(), 25);
    }

    #[test]
    fn test_set_temperature() {
        let mut thermometer = SmartThermometer::new("Кухня".to_string(), 20);
        thermometer.set_temperature(30);
        assert_eq!(thermometer.temperature(), 30);
    }

    #[test]
    fn test_set_temperature_negative() {
        let mut thermometer = SmartThermometer::new("Улица".to_string(), 5);
        thermometer.set_temperature(-15);
        assert_eq!(thermometer.temperature(), -15);
    }

    #[test]
    fn test_set_temperature_zero() {
        let mut thermometer = SmartThermometer::new("Морозилка".to_string(), 10);
        thermometer.set_temperature(0);
        assert_eq!(thermometer.temperature(), 0);
    }

    #[test]
    fn test_trait_name() {
        let thermometer = SmartThermometer::new("Ванная".to_string(), 24);
        let device: &dyn ReportDevice = &thermometer;
        assert_eq!(device.name(), "Ванная");
    }

    #[test]
    fn test_print_status() {
        let thermometer = SmartThermometer::new("Кухня".to_string(), 22);
        // Просто проверяем, что метод не паникует
        thermometer.print_status();
    }

    #[test]
    fn test_clone() {
        let thermometer = SmartThermometer::new("Кухня".to_string(), 22);
        let cloned = thermometer.clone();
        assert_eq!(thermometer, cloned);
    }

    #[test]
    fn test_partial_eq() {
        let t1 = SmartThermometer::new("Кухня".to_string(), 22);
        let t2 = SmartThermometer::new("Кухня".to_string(), 22);
        let t3 = SmartThermometer::new("Кухня".to_string(), 23);
        let t4 = SmartThermometer::new("Зал".to_string(), 22);

        assert_eq!(t1, t2);
        assert_ne!(t1, t3);
        assert_ne!(t1, t4);
    }

    #[test]
    fn test_debug() {
        let thermometer = SmartThermometer::new("Кухня".to_string(), 22);
        let debug_str = format!("{:?}", thermometer);
        assert!(debug_str.contains("SmartThermometer"));
        assert!(debug_str.contains("Кухня"));
        assert!(debug_str.contains("22"));
    }
}
