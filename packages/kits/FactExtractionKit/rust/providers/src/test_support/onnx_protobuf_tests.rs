// codechi:test zut
use super::{delimited, integer, varint};

#[test]
fn onnx_protobuf_encodes_wire_format() {
    let rows: [(&str, Vec<u8>, Vec<u8>); 6] = [
        ("varint 0", varint(0), vec![0x00]),
        ("varint 127", varint(127), vec![0x7f]),
        ("varint 128", varint(128), vec![0x80, 0x01]),
        ("varint 300", varint(300), vec![0xac, 0x02]),
        ("integer field 1 value 8", integer(1, 8), vec![0x08, 0x08]),
        ("delimited field 2 ab", delimited(2, b"ab"), vec![0x12, 0x02, b'a', b'b']),
    ];
    for (case, actual, expected) in rows {
        assert_eq!(actual, expected, "{case}");
    }
}
