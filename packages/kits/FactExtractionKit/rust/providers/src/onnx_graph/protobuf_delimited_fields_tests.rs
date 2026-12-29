// codechi:test zut
use super::*;

#[test]
fn protobuf_delimited_fields_returns_each_length_delimited_field() {
    let ten_byte_varint = [0x08, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01];
    let past_u64 = [0x08, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x02];
    let eleven_byte_varint = [0x08, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00];
    let rows: [(&str, &[u8], Option<Vec<(u64, &[u8])>>); 16] = [
        ("empty", &[], Some(vec![])),
        ("one string", &[0x0a, 0x02, b'h', b'i'], Some(vec![(1, &b"hi"[..])])),
        ("varint skipped", &[0x08, 0x96, 0x01, 0x12, 0x01, b'x'], Some(vec![(2, &b"x"[..])])),
        ("fixed64 skipped", &[0x09, 1, 2, 3, 4, 5, 6, 7, 8, 0x1a, 0x00], Some(vec![(3, &b""[..])])),
        ("fixed32 skipped", &[0x15, 1, 2, 3, 4], Some(vec![])),
        ("two-byte key", &[0x82, 0x01, 0x01, b'z', 0x0a, 0x00], Some(vec![(16, &b"z"[..]), (1, &b""[..])])),
        ("ten-byte varint", &ten_byte_varint, Some(vec![])),
        ("length past the end", &[0x0a, 0x05, b'a'], None),
        ("fixed32 cut short", &[0x15, 1, 2], None),
        ("fixed64 cut short", &[0x09, 1, 2, 3, 4, 5, 6, 7], None),
        ("unterminated varint", &[0x08, 0x80], None),
        ("varint past 64 bits", &past_u64, None),
        ("eleven-byte varint", &eleven_byte_varint, None),
        ("wire type 3", &[0x0b], None),
        ("wire type 6", &[0x0e, 0x00], None),
        ("field number 0", &[0x02, 0x00], None),
    ];
    for (case, bytes, expected) in rows {
        assert_eq!(protobuf_delimited_fields(bytes), expected, "{case}");
    }
}
