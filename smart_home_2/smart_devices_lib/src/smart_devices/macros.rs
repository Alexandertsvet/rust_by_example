#[macro_export]
macro_rules! macro_room {
    ($name:expr $(,)?) => {
        $crate::smart_devices::room::Room::new($name)
    };
    ($name:expr, $( ($key:expr, $device:expr) ),+ $(,)?) => {{
        let mut room = $crate::smart_devices::room::Room::new($name);
        $(
            room.add_device($key, $crate::smart_devices::smart_devices_mod::SmartDevice::from($device));
        )+
        room
    }};
}
