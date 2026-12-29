use super::*;

#[test]
fn encode_integer_one_is_tag_01_then_eight_bytes_big_endian() {
    assert_eq!(
        encoded(ValueRef::Integer(1)),
        [0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01]
    );
}

#[test]
fn encode_integer_minus_one_is_tag_01_then_twos_complement() {
    assert_eq!(
        encoded(ValueRef::Integer(-1)),
        [0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]
    );
}

#[test]
fn encode_real_one_is_tag_02_then_ieee_bits() {
    assert_eq!(
        encoded(ValueRef::Real(1.0)),
        [0x02, 0x3f, 0xf0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    );
}

#[test]
fn encode_real_negative_zero_keeps_the_sign_bit() {
    assert_eq!(
        encoded(ValueRef::Real(-0.0)),
        [0x02, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]
    );
}

#[test]
fn encode_text_one_is_tag_03_then_length_then_bytes() {
    assert_eq!(
        encoded(ValueRef::Text(b"1")),
        [0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x31]
    );
}

#[test]
fn encode_blob_0x31_is_tag_04_then_length_then_bytes() {
    assert_eq!(
        encoded(ValueRef::Blob(&[0x31])),
        [0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x31]
    );
}

#[test]
fn encode_null_is_tag_05_only() {
    assert_eq!(encoded(ValueRef::Null), [0x05]);
}
