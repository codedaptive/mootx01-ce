pub(super) fn first_json_object(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let (mut depth, mut in_string, mut escaped) = (0usize, false, false);
    for (offset, character) in text[start..].char_indices() {
        if in_string {
            if escaped { escaped = false; }
            else if character == '\\' { escaped = true; }
            else if character == '"' { in_string = false; }
            continue;
        }
        match character {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 { return Some(&text[start..start + offset + 1]); }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
#[path = "first_json_object_tests.rs"]
mod tests;
