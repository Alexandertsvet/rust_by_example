use smart_devices_lib::macro_room;
use smart_devices_lib::smart_devices::home::SmartHome;
use smart_devices_lib::smart_devices::room;
use smart_devices_lib::smart_devices::socket;
use smart_devices_lib::smart_devices::thermometer;

fn main() {
    let thermometer_1 = thermometer::SmartThermometer::new("thermometer_1".to_string(), 36);
    let thermometer_12 = thermometer::SmartThermometer::new("thermometer_12".to_string(), 37);
    let socket_1 = socket::SmartSocket::new("socket_1".to_string(), true, 220);
    let socket_2 = socket::SmartSocket::new("socket_2".to_string(), true, 220);

    // 1. Создаем пустую комнату
    let mut bedroom_1 = room::Room::new("Спальня_1");
    bedroom_1.add_device("Градусник у окна", thermometer_1);
    bedroom_1.add_device("Градусник у двери", thermometer_12);

    let bedroom_2 = macro_room!["Спальня_2", ("Розетка у кровати", socket_2),];
    let bedroom_3 = macro_room!["Спальня_3", ("Розетка у для телевизоры", socket_1),];

    let mut smart_home = SmartHome::new("ДАЧА");

    smart_home.add_room("спальная комната_1", bedroom_1);
    smart_home.add_room("спальная комната_2", bedroom_2);
    smart_home.add_room("спальная комната_3", bedroom_3);

    let result = smart_home.print_report();

    println!("{}", result);
}
