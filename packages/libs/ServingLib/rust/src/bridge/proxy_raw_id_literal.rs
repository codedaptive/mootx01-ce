use crate::frames::JsonValue;

pub(crate) fn proxy_raw_id_literal(frame: &[u8]) -> Option<&str> {
    let mut at = skip_whitespace(frame, 0);
    if frame.get(at) != Some(&b'{') {
        return None;
    }
    at += 1;
    let mut found = None;
    loop {
        at = skip_whitespace(frame, at);
        match frame.get(at)? {
            b'}' => return found,
            b',' => {
                at += 1;
                continue;
            }
            _ => {}
        }
        let key_end = string_end(frame, at)?;
        let value_start = skip_whitespace(frame, skip_whitespace(frame, key_end) + 1);
        let value_end = value_end(frame, value_start)?;
        if is_id_key(&frame[at..key_end]) {
            found = std::str::from_utf8(&frame[value_start..value_end]).ok();
        }
        at = value_end;
    }
}

fn skip_whitespace(frame: &[u8], mut at: usize) -> usize {
    while frame.get(at).is_some_and(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r')) {
        at += 1;
    }
    at
}

fn is_id_key(key: &[u8]) -> bool {
    key == b"\"id\"" || matches!(JsonValue::parse(key), Ok(JsonValue::String(k)) if k == "id")
}

fn value_end(frame: &[u8], at: usize) -> Option<usize> {
    match frame.get(at)? {
        b'"' => string_end(frame, at),
        b'{' | b'[' => container_end(frame, at),
        _ => {
            let length = frame[at..]
                .iter()
                .position(|byte| matches!(byte, b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r'))?;
            Some(at + length)
        }
    }
}

fn string_end(frame: &[u8], at: usize) -> Option<usize> {
    let mut i = at + 1;
    loop {
        match frame.get(i)? {
            b'\\' => i += 2,
            b'"' => return Some(i + 1),
            _ => i += 1,
        }
    }
}

fn container_end(frame: &[u8], at: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = at;
    loop {
        match frame.get(i)? {
            b'"' => {
                i = string_end(frame, i)?;
                continue;
            }
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
        i += 1;
    }
}
