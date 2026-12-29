use crate::onnx_graph::{protobuf_delimited_fields, protobuf_varint};

pub(super) fn graph_prefill_tokens(model: &[u8]) -> Option<usize> {
    let graph = last(model, 7)?;
    let input = protobuf_delimited_fields(graph)?.into_iter()
        .filter(|(number, _)| *number == 11).map(|(_, value_info)| value_info)
        .find(|value_info| last(value_info, 1) == Some(b"input_ids".as_slice()))?;
    let shape = last(last(last(input, 2)?, 1)?, 2)?;
    let dimensions: Vec<Option<u64>> = protobuf_delimited_fields(shape)?.into_iter()
        .filter(|(number, _)| *number == 1).map(|(_, dimension)| dim_value(dimension)).collect();
    match dimensions[..] {
        [Some(1), Some(width)] if width > 0 => usize::try_from(width).ok(),
        _ => None,
    }
}

fn last(message: &[u8], number: u64) -> Option<&[u8]> {
    protobuf_delimited_fields(message)?.into_iter().rev().find(|(field, _)| *field == number).map(|(_, payload)| payload)
}

fn dim_value(mut dimension: &[u8]) -> Option<u64> {
    (protobuf_varint(&mut dimension)? == 8).then_some(())?;
    protobuf_varint(&mut dimension)
}
