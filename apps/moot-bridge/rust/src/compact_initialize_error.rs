/// Compacts the last top-level decoded `error` member of an already validated
/// object. Only JSON whitespace outside strings is removed; all other value
/// bytes, including duplicate members and number/escape spellings, survive.
/// Returns `None` when the reply has no top-level `error` member with a
/// value; a key that fails to decode is treated as not `error`.
pub(crate) fn compact_initialize_error(reply: &str) -> Option<String> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut string_start = 0;
    let mut value_start = None;
    let mut is_error = false;
    let mut token = None;
    for (offset, byte) in reply.bytes().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
                if depth == 1 && value_start.is_none() {
                    is_error = serde_json::from_str::<String>(&reply[string_start..=offset])
                        .is_ok_and(|key| key == "error");
                }
            }
            continue;
        }
        match byte {
            b'"' => {
                in_string = true;
                string_start = offset;
            }
            b'{' | b'[' => depth += 1,
            b':' if depth == 1 => value_start = Some(offset + 1),
            b',' | b'}' if depth == 1 => {
                if is_error {
                    let start = value_start?;
                    token = Some(&reply[start..offset]);
                }
                if byte == b'}' {
                    break;
                }
                value_start = None;
                is_error = false;
            }
            b'}' | b']' => depth -= 1,
            _ => {}
        }
    }

    let token = token?;
    let mut compact = String::with_capacity(token.len());
    in_string = false;
    escaped = false;
    for character in token.chars() {
        if in_string {
            compact.push(character);
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
            }
        } else if character == '"' {
            in_string = true;
            compact.push(character);
        } else if !matches!(character, ' ' | '\t' | '\n' | '\r') {
            compact.push(character);
        }
    }
    Some(compact)
}
