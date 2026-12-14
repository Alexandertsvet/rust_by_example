#[macro_export]
macro_rules! macro_room {
    ($name:expr $(, ($key:expr, $device:expr) )* $(,)? ) => {{
        let mut room = $crate::smart_devices::room::Room::new($name);
        $(
            room.add_device($key, $device);
        )*
        room
    }};
}
