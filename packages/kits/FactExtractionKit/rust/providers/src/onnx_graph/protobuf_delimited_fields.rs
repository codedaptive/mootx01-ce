use super::protobuf_varint;

pub(crate) fn protobuf_delimited_fields(bytes: &[u8]) -> Option<Vec<(u64, &[u8])>> {
    let mut rest = bytes;
    let mut fields = Vec::new();
    while !rest.is_empty() {
        let key = protobuf_varint(&mut rest)?;
        let field = key >> 3;
        if field == 0 {
            return None;
        }
        match key & 7 {
            0 => {
                protobuf_varint(&mut rest)?;
            }
            1 => rest = rest.get(8..)?,
            5 => rest = rest.get(4..)?,
            2 => {
                let length = usize::try_from(protobuf_varint(&mut rest)?).ok()?;
                if length > rest.len() {
                    return None;
                }
                let (payload, tail) = rest.split_at(length);
                fields.push((field, payload));
                rest = tail;
            }
            _ => return None,
        }
    }
    Some(fields)
}

#[cfg(test)]
#[path = "protobuf_delimited_fields_tests.rs"]
mod tests;
