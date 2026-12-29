// codechi:test zit
use super::model_naming_weights;
use crate::onnx_graph::onnx_external_locations;

#[test]
fn model_naming_weights_names_its_location_in_the_external_data_entry() {
    let short: [u8; 19] = [
        0x3a, 0x11, 0x2a, 0x0f, 0x6a, 0x0d, 0x0a, 0x08, b'l', b'o', b'c', b'a', b't', b'i', b'o', b'n', 0x12, 0x01, b'w',
    ];
    assert_eq!(model_naming_weights("w"), short);
    for length in [1, 127, 128, 300, 20000] {
        let location = "x".repeat(length);
        assert_eq!(onnx_external_locations(&model_naming_weights(&location)), Some(vec![location.clone()]), "length {length}");
    }
}
