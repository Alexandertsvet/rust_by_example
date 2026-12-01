use smart_home::smart_devices::functions::get_random_number;
use smart_home::smart_devices::home::SmartHouse;
use smart_home::smart_devices::room::Room;
use smart_home::smart_devices::smart_devices_mod::SmartDevice;
use smart_home::smart_devices::socket::SmartSocket;
use smart_home::smart_devices::thermometer::SmartThermometer;

fn main() {
    // --- Создание экземпляр умного дома ---
    // --- Дача ---
    // кол-во комнат в доме
    let total_rooms = 2;
    // максимальное кол-во устройств в комнате
    let max_devise_count = 3;
    // иницилизация дома
    let mut smart_house = SmartHouse::new("Дача".to_string(), Vec::with_capacity(total_rooms));
    // --- Комната 1 ---
    let room1 = Room::new(
        "Комната_1".to_string(),
        Vec::with_capacity(max_devise_count),
    );
    // --- Комната 2 ---
    let room2 = Room::new(
        "Комната_2".to_string(),
        Vec::with_capacity(max_devise_count),
    );
    // --- Добавление комнат в дом ---
    smart_house.rooms.push(room1);
    smart_house.rooms.push(room2);
    // --- инициализация устройств ---
    // для комныт 1 ---
    let t1_room1 = SmartDevice::Thermometer(SmartThermometer::new(
        "Комнатный".to_string(),
        get_random_number(15, 20),
    ));
    let t2_room1 = SmartDevice::Thermometer(SmartThermometer::new("Оконный".to_string(), 25));
    let s1_room1 = SmartDevice::Socket(SmartSocket::new("Телевизор".to_string(), true, 220));
    // --- для комныт 2 ---
    let t1_room2 = SmartDevice::Thermometer(SmartThermometer::new(
        "Комнатный".to_string(),
        get_random_number(15, 20),
    ));
    let t2_room2 = SmartDevice::Thermometer(SmartThermometer::new("Оконный".to_string(), 24));
    let s1_room2 = SmartDevice::Socket(SmartSocket::new("Холодильник".to_string(), true, 220));
    // Добавление устройств в комнаты
    smart_house.room_mut(0).devices.push(t1_room1);
    smart_house.room_mut(0).devices.push(t2_room1);
    smart_house.room_mut(0).devices.push(s1_room1);
    smart_house.room_mut(1).devices.push(t1_room2);
    smart_house.room_mut(1).devices.push(t2_room2);
    smart_house.room_mut(1).devices.push(s1_room2);
    // отчет по всему дому
    let result = smart_house.print_report();

    println!("{}", result);
    // выключает розетку (телевизор) в 1 комнате
    let device = smart_house.room_mut(0).device_mut(2);
    // если устройство является розеткой, то можно вызвать метод `turn_off`
    if let SmartDevice::Socket(socket) = device {
        socket.turn_off();
    }
    // вывод отчета после действия - включить розетку (телевизор) в 1 комнате
    let result = smart_house.print_report();

    println!("{}", result);
}
