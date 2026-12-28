#![cfg(target_os = "linux")]

use zbus::{
    Message,
    message::{Flags, Header},
    zvariant::serialized::Data,
};

// Use a locally serialized message, with no bus or peer involved.
fn header_data(code: u8, flags: u8) -> Data<'static, 'static> {
    let msg = Message::method_call("/example", "Ping")
        .unwrap()
        .build(&())
        .unwrap();
    let mut bytes = msg.data().bytes().to_vec();
    // D-Bus fixed header and field-array length precede the first field (Path).
    assert_eq!(bytes[16], 1);
    bytes[16] = code;
    bytes[2] = flags;
    Data::new(bytes, msg.data().context())
}

#[test]
fn unknown_fields_are_consumed_without_losing_the_next_field() {
    for code in [10, 42, 255] {
        let data = header_data(code, 0);
        let (header, _) = data.deserialize::<Header<'_>>().unwrap();
        assert!(header.path().is_none());
        assert_eq!(header.member().unwrap().as_str(), "Ping");
    }
    assert!(header_data(0, 0).deserialize::<Header<'_>>().is_err());
}

#[test]
fn unknown_flag_bits_are_ignored_and_known_bits_survive() {
    let data = header_data(1, 0xfa);
    let (header, _) = data.deserialize::<Header<'_>>().unwrap();
    assert_eq!(header.primary().flags().bits(), Flags::NoAutoStart as u8);
    assert_eq!(header.path().unwrap().as_str(), "/example");
}
