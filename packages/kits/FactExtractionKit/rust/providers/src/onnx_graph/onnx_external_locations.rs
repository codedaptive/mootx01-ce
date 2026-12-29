use super::protobuf_delimited_fields;

const MAXIMUM_DEPTH: usize = 64;

#[derive(Clone, Copy)]
enum Message {
    Model,
    Function,
    Graph,
    Node,
    Attribute,
    Tensor,
    SparseTensor,
    Entry,
}

pub(crate) fn onnx_external_locations(model: &[u8]) -> Option<Vec<String>> {
    let mut locations = Vec::new();
    collect(model, Message::Model, 0, &mut locations)?;
    Some(locations)
}

fn collect(bytes: &[u8], message: Message, depth: usize, locations: &mut Vec<String>) -> Option<()> {
    if depth > MAXIMUM_DEPTH {
        return None;
    }
    let fields = protobuf_delimited_fields(bytes)?;
    if let Message::Entry = message {
        return entry(&fields, locations);
    }
    for (number, payload) in fields {
        if let Some(child) = child(message, number) {
            collect(payload, child, depth + 1, locations)?;
        }
    }
    Some(())
}

fn child(message: Message, number: u64) -> Option<Message> {
    match (message, number) {
        (Message::Model, 7) | (Message::Attribute, 6 | 11) => Some(Message::Graph),
        (Message::Model, 25) => Some(Message::Function),
        (Message::Function, 7) | (Message::Graph, 1) => Some(Message::Node),
        (Message::Node, 5) => Some(Message::Attribute),
        (Message::Graph, 5) | (Message::Attribute, 5 | 10) | (Message::SparseTensor, 1 | 2) => Some(Message::Tensor),
        (Message::Graph, 15) | (Message::Attribute, 22 | 23) => Some(Message::SparseTensor),
        (Message::Tensor, 13) => Some(Message::Entry),
        _ => None,
    }
}

fn entry(fields: &[(u64, &[u8])], locations: &mut Vec<String>) -> Option<()> {
    let last = |number| fields.iter().rev().find(|(field, _)| *field == number).map(|(_, payload)| *payload);
    if last(1) != Some(b"location".as_slice()) {
        return Some(());
    }
    let location = std::str::from_utf8(last(2).unwrap_or_default()).ok()?;
    if !locations.iter().any(|seen| seen == location) {
        locations.push(location.to_string());
    }
    Some(())
}

#[cfg(test)]
#[path = "onnx_external_locations_tests.rs"]
mod tests;
