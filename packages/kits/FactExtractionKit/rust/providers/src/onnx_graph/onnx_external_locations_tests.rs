// codechi:test zit
use super::*;
use crate::test_support::onnx_protobuf::delimited;

fn tensor(location: &[u8]) -> Vec<u8> {
    let entry = [delimited(1, b"location"), delimited(2, location)].concat();
    [delimited(8, b"w"), delimited(13, &entry)].concat()
}

fn model(graph: &[u8]) -> Vec<u8> {
    delimited(7, graph)
}

fn node_with(attribute: &[u8]) -> Vec<u8> {
    delimited(1, &[delimited(4, b"If"), delimited(5, attribute)].concat())
}

fn nested_graphs(levels: usize) -> Vec<u8> {
    (0..levels).fold(delimited(5, &tensor(b"deep.weights")), |graph, _| node_with(&delimited(6, &graph)))
}

#[test]
fn onnx_external_locations_reads_every_location_entry() {
    let literal: &[u8] = &[
        0x08, 0x08, 0x3a, 0x15, 0x2a, 0x13, 0x6a, 0x11, 0x0a, 0x08, b'l', b'o', b'c', b'a', b't', b'i', b'o', b'n',
        0x12, 0x05, b'w', b'.', b'b', b'i', b'n',
    ];
    let sparse = [delimited(1, &tensor(b"values.weights")), delimited(2, &tensor(b"indices.weights"))].concat();
    let function_node = [delimited(4, b"Constant"), delimited(5, &delimited(5, &tensor(b"function.weights")))].concat();
    let function = [delimited(1, b"f"), delimited(7, &function_node)].concat();
    let offset_entry = [delimited(1, b"offset"), delimited(2, b"not.a.location")].concat();
    let value_first = [delimited(2, b"late.weights"), delimited(1, b"location")].concat();
    let rows: [(&str, Vec<u8>, Option<Vec<&str>>); 16] = [
        ("hand-written initializer", literal.to_vec(), Some(vec!["w.bin"])),
        ("zero bytes", vec![], Some(vec![])),
        ("graph without external data", model(&delimited(2, b"g")), Some(vec![])),
        ("subgraph of a node attribute", model(&node_with(&delimited(6, &delimited(5, &tensor(b"sub.weights"))))),
            Some(vec!["sub.weights"])),
        ("attribute tensor list", model(&node_with(&delimited(10, &tensor(b"list.weights")))), Some(vec!["list.weights"])),
        ("graph list", model(&node_with(&delimited(11, &delimited(5, &tensor(b"g.weights"))))), Some(vec!["g.weights"])),
        ("sparse initializer", model(&delimited(15, &sparse)), Some(vec!["values.weights", "indices.weights"])),
        ("function node", delimited(25, &function), Some(vec!["function.weights"])),
        ("duplicates once, in order", model(&[delimited(5, &tensor(b"b.weights")), delimited(5, &tensor(b"a.weights")),
            delimited(5, &tensor(b"b.weights"))].concat()), Some(vec!["b.weights", "a.weights"])),
        ("other keys ignored", model(&delimited(5, &delimited(13, &offset_entry))), Some(vec![])),
        ("value before key", model(&delimited(5, &delimited(13, &value_first))), Some(vec!["late.weights"])),
        ("packed floats not read as a message", model(&node_with(&delimited(7, &[0xff; 8]))), Some(vec![])),
        ("invalid UTF-8 location", model(&delimited(5, &tensor(&[0xff, 0xfe]))), None),
        ("truncated graph", vec![0x3a, 0x02, 0x0a, 0x05], None),
        ("nesting within the bound", model(&nested_graphs(10)), Some(vec!["deep.weights"])),
        ("nesting past the bound", model(&nested_graphs(30)), None),
    ];
    for (case, bytes, expected) in rows {
        let expected = expected.map(|names| names.into_iter().map(String::from).collect::<Vec<_>>());
        assert_eq!(onnx_external_locations(&bytes), expected, "{case}");
    }
}
