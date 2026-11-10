use super::functions::ReportDevice;
use super::smart_devices_mod::SmartDevice;

/// Комната умного дома — именованная коллекция устройств.
///
/// Содержит имя комнаты и вектор [`SmartDevice`]. Устройства можно
/// получать по индексу (включая мутабельный доступ) и печатать
/// общий отчёт по всем устройствам через [`print_report`](Room::print_report).
///
/// Комнаты вкладываются в [`SmartHouse`](super::home::SmartHouse),
/// который агрегирует отчёты по всем комнатам.
///
/// # Examples
///
/// ```
/// use smart_home::smart_devices::room::Room;
/// use smart_home::smart_devices::smart_devices_mod::SmartDevice;
/// use smart_home::smart_devices::thermometer::SmartThermometer;
/// use smart_home::smart_devices::socket::SmartSocket;
///
/// let room = Room::new(
///     "Гостиная".to_string(),
///     vec![
///         SmartDevice::Thermometer(SmartThermometer::new("Термометр".to_string(), 22)),
///         SmartDevice::Socket(SmartSocket::new("Розетка".to_string(), true, 500)),
///     ],
/// );
///
/// assert_eq!(room.name, "Гостиная");
/// assert_eq!(room.devices.len(), 2);
/// ```
#[derive(Debug)]
pub struct Room {
    /// Имя комнаты (например, «Гостиная» или «Кухня»).
    pub name: String,
    /// Устройства в комнате. Порядок сохраняется.
    pub devices: Vec<SmartDevice>,
}

impl Room {
    /// Создаёт новую комнату с заданным именем и списком устройств.
    ///
    /// # Аргументы
    ///
    /// * `name` — имя комнаты.
    /// * `devices` — вектор устройств (может быть пустым).
    ///
    /// # Examples
    ///
    /// ```
    /// use smart_home::smart_devices::room::Room;
    ///
    /// let empty = Room::new("Кладовая".to_string(), vec![]);
    /// assert!(empty.devices.is_empty());
    /// ```
    pub fn new(name: String, devices: Vec<SmartDevice>) -> Self {
        Self { name, devices }
    }

    /// Возвращает ссылку на устройство по индексу.
    ///
    /// # Panics
    ///
    /// Паникует, если `index >= self.devices.len()`. Сообщение содержит
    /// индекс и имя комнаты, например:
    /// `"Индекс устройства 5 выходит за пределы комнаты Гостиная!"`.
    ///
    /// # Examples
    ///
    /// ```
    /// use smart_home::smart_devices::room::Room;
    /// use smart_home::smart_devices::smart_devices_mod::SmartDevice;
    /// use smart_home::smart_devices::thermometer::SmartThermometer;
    /// use smart_home::smart_devices::functions::ReportDevice;
    ///
    /// let room = Room::new(
    ///     "Кухня".to_string(),
    ///     vec![SmartDevice::Thermometer(SmartThermometer::new("Т".to_string(), 20))],
    /// );
    /// assert_eq!(room.device(0).name(), "Т");
    /// ```
    ///
    /// ```should_panic
    /// use smart_home::smart_devices::room::Room;
    ///
    /// let room = Room::new("Пустая".to_string(), vec![]);
    /// room.device(0); // паника: индекс вне границ
    /// ```
    pub fn device(&self, index: usize) -> &SmartDevice {
        if index >= self.devices.len() {
            panic!(
                "Индекс устройства {} выходит за пределы комнаты {}!",
                index, self.name
            );
        }
        &self.devices[index]
    }

    /// Возвращает мутабельную ссылку на устройство по индексу.
    ///
    /// Позволяет изменять состояние устройства на месте — например,
    /// включить розетку или изменить температуру термометра.
    ///
    /// # Panics
    ///
    /// Паникует, если `index >= self.devices.len()`. Сообщение содержит
    /// индекс и имя комнаты, как у [`device`](Room::device).
    ///
    /// # Examples
    ///
    /// ```
    /// use smart_home::smart_devices::room::Room;
    /// use smart_home::smart_devices::smart_devices_mod::SmartDevice;
    /// use smart_home::smart_devices::socket::SmartSocket;
    ///
    /// let mut room = Room::new(
    ///     "Офис".to_string(),
    ///     vec![SmartDevice::Socket(SmartSocket::new("Р".to_string(), false, 100))],
    /// );
    ///
    /// if let SmartDevice::Socket(s) = room.device_mut(0) {
    ///     s.turn_on();
    /// }
    /// ```
    ///
    /// ```should_panic
    /// use smart_home::smart_devices::room::Room;
    ///
    /// let mut room = Room::new("Пустая".to_string(), vec![]);
    /// room.device_mut(0); // паника: индекс вне границ
    /// ```
    pub fn device_mut(&mut self, index: usize) -> &mut SmartDevice {
        if index >= self.devices.len() {
            panic!(
                "Индекс устройства {} выходит за пределы комнаты {}!",
                index, self.name
            );
        }
        &mut self.devices[index]
    }

    /// Печатает отчёт по комнате: имя и статус каждого устройства.
    ///
    /// Формат:
    /// ```text
    /// Комната: <имя>
    /// <статус устройства 1>
    ///
    /// <статус устройства 2>
    ///
    /// ```
    /// Статус каждого устройства печатается его собственным
    /// [`print_status`](ReportDevice::print_status), поэтому формат
    /// зависит от типа устройства (термометр или розетка).
    /// Для пустой комнаты печатается только заголовок.
    ///
    /// # Examples
    ///
    /// ```
    /// use smart_home::smart_devices::room::Room;
    /// use smart_home::smart_devices::smart_devices_mod::SmartDevice;
    /// use smart_home::smart_devices::thermometer::SmartThermometer;
    ///
    /// let room = Room::new(
    ///     "Спальня".to_string(),
    ///     vec![SmartDevice::Thermometer(SmartThermometer::new("Т".to_string(), 18))],
    /// );
    /// room.print_report();
    /// // Комната: Спальня
    /// // Термометр Т: Текущая температура: 18°C
    /// ```
    pub fn print_report(&self) -> String {
        let mut report = format!("{{\"Комната\":\"{}\"}}\n", self.name);
        println!("Комната: {}", self.name);
        for device in &self.devices {
            device.print_status();
            println!();
            match device {
                SmartDevice::Thermometer(t) => {
                    report.push_str(&format!(
                        "{{\"Термометр\":\"{}\", \"Температура\":\"{}°C\"}}\n",
                        t.name(),
                        t.temperature()
                    ));
                }
                SmartDevice::Socket(s) => {
                    let status = if s.is_enabled() {
                        "Включена"
                    } else {
                        "Выключена"
                    };
                    report.push_str(&format!(
                        "{{\"Розетка\": \"{}\", \"Статус\": \"{}\", \"Мощность\": \"{}Вт\"}}\n",
                        s.name(),
                        status,
                        s.power()
                    ));
                }
            }
        }
        report
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::smart_devices::smart_devices_mod::SmartDevice;
    use crate::smart_devices::socket::SmartSocket;
    use crate::smart_devices::thermometer::SmartThermometer;

    fn thermometer(name: &str, temp: i64) -> SmartDevice {
        SmartDevice::Thermometer(SmartThermometer::new(name.to_string(), temp))
    }

    fn socket(name: &str, is_on: bool, power: u64) -> SmartDevice {
        SmartDevice::Socket(SmartSocket::new(name.to_string(), is_on, power))
    }

    fn empty_room() -> Room {
        Room::new("Пустая".to_string(), vec![])
    }

    fn room_with_devices() -> Room {
        Room::new(
            "Гостиная".to_string(),
            vec![thermometer("Термометр", 22), socket("Розетка", true, 500)],
        )
    }

    // --- Конструктор ---

    #[test]
    fn test_new_sets_name_and_devices() {
        let r = room_with_devices();
        assert_eq!(r.name, "Гостиная");
        assert_eq!(r.devices.len(), 2);
    }

    #[test]
    fn test_new_empty_devices() {
        let r = empty_room();
        assert_eq!(r.name, "Пустая");
        assert!(r.devices.is_empty());
    }

    #[test]
    fn test_get_device_returns_first() {
        let r = room_with_devices();
        assert_eq!(r.device(0).name(), "Термометр");
    }

    #[test]
    fn test_get_device_returns_second() {
        let r = room_with_devices();
        assert_eq!(r.device(1).name(), "Розетка");
    }

    #[test]
    fn test_get_device_returns_correct_variant() {
        let r = room_with_devices();
        assert!(matches!(r.device(0), SmartDevice::Thermometer(_)));
        assert!(matches!(r.device(1), SmartDevice::Socket(_)));
    }

    #[test]
    #[should_panic(expected = "выходит за пределы комнаты")]
    fn test_get_device_index_out_of_bounds() {
        let r = room_with_devices();
        r.device(2);
    }

    #[test]
    #[should_panic(expected = "выходит за пределы комнаты")]
    fn test_get_device_on_empty_room_panics() {
        let r = empty_room();
        r.device(0);
    }

    #[test]
    #[should_panic(expected = "Гостиная")]
    fn test_get_device_panic_message_contains_room_name() {
        let r = room_with_devices();
        r.device(99);
    }

    #[test]
    #[should_panic(expected = "Индекс устройства 5")]
    fn test_get_device_panic_message_contains_index() {
        let r = room_with_devices();
        r.device(5);
    }

    #[test]
    fn test_device_mut_allows_modification() {
        let mut r = Room::new("Кухня".to_string(), vec![socket("Розетка", false, 100)]);
        if let SmartDevice::Socket(s) = r.device_mut(0) {
            s.turn_on();
        } else {
            panic!("Ожидался вариант Socket");
        }
        if let SmartDevice::Socket(s) = r.device(0) {
            assert!(s.is_enabled());
        } else {
            panic!("Ожидался вариант Socket");
        }
    }

    #[test]
    fn test_device_mut_thermometer_temperature() {
        let mut r = Room::new("Спальня".to_string(), vec![thermometer("Термометр", 18)]);
        if let SmartDevice::Thermometer(t) = r.device_mut(0) {
            t.set_temperature(25);
        } else {
            panic!("Ожидался вариант Thermometer");
        }
        if let SmartDevice::Thermometer(t) = r.device(0) {
            assert_eq!(t.temperature(), 25);
        } else {
            panic!("Ожидался вариант Thermometer");
        }
    }

    #[test]
    fn test_device_mut_does_not_change_name() {
        let mut r = room_with_devices();
        let _ = r.device_mut(0);
        assert_eq!(r.device(0).name(), "Термометр");
    }

    #[test]
    #[should_panic(expected = "выходит за пределы комнаты")]
    fn test_device_mut_index_out_of_bounds() {
        let mut r = room_with_devices();
        r.device_mut(2);
    }

    #[test]
    #[should_panic(expected = "выходит за пределы комнаты")]
    fn test_device_mut_on_empty_room_panics() {
        let mut r = empty_room();
        r.device_mut(0);
    }

    #[test]
    fn test_print_report_does_not_panic_with_devices() {
        room_with_devices().print_report();
    }

    #[test]
    fn test_print_report_does_not_panic_empty_room() {
        empty_room().print_report();
    }

    #[test]
    fn test_print_report_does_not_panic_after_mutation() {
        let mut r = room_with_devices();
        if let SmartDevice::Socket(s) = r.device_mut(1) {
            s.turn_off();
        }
        r.print_report();
    }

    #[test]
    fn test_many_devices_iteration() {
        let r = Room::new(
            "Дом".to_string(),
            vec![
                thermometer("T1", 10),
                socket("S1", true, 100),
                thermometer("T2", 20),
                socket("S2", false, 200),
            ],
        );
        assert_eq!(r.devices.len(), 4);
        let names: Vec<&str> = r.devices.iter().map(|d| d.name()).collect();
        assert_eq!(names, vec!["T1", "S1", "T2", "S2"]);
    }

    #[test]
    fn test_devices_vec_is_public_and_accessible() {
        let r = room_with_devices();
        assert_eq!(r.devices[0].name(), "Термометр");
        assert_eq!(r.devices[1].name(), "Розетка");
    }

    #[test]
    #[should_panic(expected = "Индекс устройства 5 выходит за пределы комнаты Гостиная!")]
    fn test_device_panic_message_full_text() {
        let r = room_with_devices();
        r.device(5);
    }
}
