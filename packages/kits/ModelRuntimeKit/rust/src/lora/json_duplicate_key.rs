use std::collections::HashSet;
use serde_json::value::RawValue;

pub fn json_duplicate_key(bytes: &[u8]) -> Option<String> {
    serde_json::from_slice::<&RawValue>(bytes).ok()?;
    let mut objects = Vec::new();
    let mut cursor = 0;
    let mut first = None;
    while let Some(&byte) = bytes.get(cursor) {
        cursor += 1;
        match byte {
            b'{' => objects.push(HashSet::new()),
            b'}' => { objects.pop()?; }
            b'"' => {
                let start = cursor - 1;
                cursor = string_end(bytes, cursor)?;
                let text = serde_json::from_slice::<String>(&bytes[start..cursor]).ok()?;
                let next = bytes[cursor..].iter().find(|b| !b.is_ascii_whitespace());
                if next == Some(&b':') && first.is_none() && !objects.last_mut()?.insert(text.clone()) {
                    first = Some(text);
                }
            }
            _ => {}
        }
    }
    first
}

fn string_end(bytes: &[u8], mut cursor: usize) -> Option<usize> {
    loop {
        match *bytes.get(cursor)? {
            b'"' => return Some(cursor + 1),
            b'\\' => cursor += 2,
            _ => cursor += 1,
        }
    }
}
