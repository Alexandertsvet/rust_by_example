#![allow(unused_mut)]
use smart_devices_lib::macro_room;
use smart_devices_lib::smart_devices::home::SmartHome;
use smart_devices_lib::smart_devices::room;
use smart_devices_lib::smart_devices::room::Room;
use smart_devices_lib::smart_devices::smart_devices_mod::SmartDevice;
use smart_devices_lib::smart_devices::smart_devices_trait::ReportDevice;
use smart_devices_lib::smart_devices::socket;
use smart_devices_lib::smart_devices::thermometer;

fn main() {
    // создаем дом
    let mut smart_home = SmartHome::new("ДАЧА");
    // создаем комнаты
    let mut bedroom = room::Room::new("Спальня");
    let mut kitchen: Room = room::Room::new("Кухня");
    // добавляем комнаты в дом
    smart_home.add_room("спальня_1_этаж", bedroom);
    smart_home.add_room("кухня_1_этаж", kitchen);
    // создаем датчики
    let mut thermometer_1 = thermometer::SmartThermometer::new("thermometer_001".to_string(), 36);
    let mut thermometer_2 = thermometer::SmartThermometer::new("thermometer_002".to_string(), 37);
    let mut thermometer_3 = thermometer::SmartThermometer::new("thermometer_003".to_string(), 37);

    let mut socket_1 = socket::SmartSocket::new("socket_001".to_string(), true, 220);
    let mut socket_2 = socket::SmartSocket::new("socket_002".to_string(), true, 220);
    let mut socket_3 = socket::SmartSocket::new("socket_003".to_string(), true, 220);
    // добавляем датчики в комнаты
    if let Some(room) = smart_home.room_mut("спальня_1_этаж") {
        room.add_device("термометр у окна", thermometer_1);
        room.add_device("рорзетка у окна", socket_1);
    }
    if let Some(room) = smart_home.room_mut("кухня_1_этаж") {
        room.add_device("термометр у окна", thermometer_2);
        room.add_device("розетка-холодильник", socket_2);
    }
    // добавление с помощью макроса
    let holl_room = macro_room!(
        "холл_1_этаж",
        ("термометр у двери", thermometer_3),
        ("розетка у двери", socket_3),
    );
    smart_home.add_room(holl_room.name.clone(), holl_room);

    // Выключаем розутку напрямую через метод умного дама
    if let Ok(SmartDevice::Socket(socet_holl)) =
        smart_home.device_mut("холл_1_этаж", "розетка у двери")
    {
        socet_holl.turn_off();
    }
    println!("//отчет по комнте кухня");
    if let Some(kitchen_ref) = smart_home.room("спальня_1_этаж") {
        println!("{}", kitchen_ref.print_report());
    }
    println!("//отчет по отделбному устройству");
    if let Ok(SmartDevice::Socket(socet_holl)) = smart_home.device("холл_1_этаж", "розетка у двери")
    {
        socet_holl.print_status();
    }

    println!("Демонстрация обработки ошибок:");
    match smart_home.device("Спальня", "розетка у двери") {
        Ok(dev) => dev.print_status(),
        Err(err) => println!("Ошибка: {}", err),
    }

    match smart_home.device("спальня_1_этаж", "холодильник") {
        Ok(dev) => dev.print_status(),
        Err(err) => println!("Ошибка: {}", err),
    }
    println!("//Итоговый отчёт:");
    let result = smart_home.print_report();
    println!("{}", result);
}
