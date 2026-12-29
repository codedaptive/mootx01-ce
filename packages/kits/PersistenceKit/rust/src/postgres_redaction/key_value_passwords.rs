pub(super) fn key_value_passwords(connection_string: &str) -> Vec<String> {
    let mut passwords = Vec::new();
    let mut at = 0;
    loop {
        at = skip_whitespace(connection_string, at);
        if at >= connection_string.len() {
            break;
        }
        let key_end = connection_string[at..]
            .find(|c: char| c.is_whitespace() || c == '=')
            .map_or(connection_string.len(), |offset| at + offset);
        if key_end == at {
            at += 1;
            continue;
        }
        let key = &connection_string[at..key_end];
        at = skip_whitespace(connection_string, key_end);
        if !connection_string[at..].starts_with('=') {
            continue;
        }
        at = skip_whitespace(connection_string, at + 1);
        let (written, resolved, next) = if connection_string[at..].starts_with('\'') {
            quoted_value(connection_string, at + 1)
        } else {
            simple_value(connection_string, at)
        };
        at = next;
        if key == "password" {
            if resolved != written {
                passwords.push(resolved);
            }
            passwords.push(written);
        }
    }
    passwords
}

fn quoted_value(connection_string: &str, start: usize) -> (String, String, usize) {
    let mut resolved = String::new();
    let mut end = connection_string.len();
    let mut next = connection_string.len();
    let mut chars = connection_string[start..].char_indices();
    while let Some((offset, c)) = chars.next() {
        match c {
            '\'' => {
                end = start + offset;
                next = end + 1;
                break;
            }
            '\\' => resolved.extend(chars.next().map(|(_, escaped)| escaped)),
            _ => resolved.push(c),
        }
    }
    (connection_string[start..end].to_owned(), resolved, next)
}

fn simple_value(connection_string: &str, start: usize) -> (String, String, usize) {
    let mut resolved = String::new();
    let mut end = connection_string.len();
    let mut chars = connection_string[start..].char_indices();
    while let Some((offset, c)) = chars.next() {
        if c.is_whitespace() {
            end = start + offset;
            break;
        }
        if c == '\\' {
            resolved.extend(chars.next().map(|(_, escaped)| escaped));
        } else {
            resolved.push(c);
        }
    }
    (connection_string[start..end].to_owned(), resolved, end)
}

fn skip_whitespace(text: &str, at: usize) -> usize {
    text[at..]
        .find(|c: char| !c.is_whitespace())
        .map_or(text.len(), |offset| at + offset)
}
