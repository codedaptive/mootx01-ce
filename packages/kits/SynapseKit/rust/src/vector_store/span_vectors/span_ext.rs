//! `encode_span_ext` / `decode_span_ext`: the span row's `ext` JSON object.

/// `{"cv":"…","e":N,"s":N}` with sorted keys and minimal JSON string
/// escaping (quote, backslash, control characters as \u00XX).
pub(crate) fn encode_span_ext(start: usize, end: usize, content_version: &str) -> String {
    let mut out = String::with_capacity(24 + content_version.len());
    out.push_str("{\"cv\":\"");
    for ch in content_version.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push_str("\",\"e\":");
    out.push_str(&end.to_string());
    out.push_str(",\"s\":");
    out.push_str(&start.to_string());
    out.push('}');
    out
}

/// Parse the `ext` JSON object written by `encode_span_ext`.
/// A flat object of string and integer members; key order is not assumed;
/// unknown members are ignored. Returns `None` for anything malformed.
pub(crate) fn decode_span_ext(text: &str) -> Option<(usize, usize, String)> {
    let mut chars = text.chars().peekable();
    fn skip_ws(it: &mut std::iter::Peekable<std::str::Chars<'_>>) {
        while matches!(it.peek(), Some(c) if c.is_whitespace()) {
            it.next();
        }
    }
    fn read_string(it: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Option<String> {
        // Opening quote already consumed by the caller.
        let mut out = String::new();
        loop {
            match it.next()? {
                '"' => return Some(out),
                '\\' => match it.next()? {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let mut code = 0u32;
                        for _ in 0..4 {
                            code = code * 16 + it.next()?.to_digit(16)?;
                        }
                        out.push(char::from_u32(code)?);
                    }
                    _ => return None,
                },
                c => out.push(c),
            }
        }
    }
    skip_ws(&mut chars);
    if chars.next()? != '{' {
        return None;
    }
    let (mut start, mut end, mut cv): (Option<usize>, Option<usize>, Option<String>) = (None, None, None);
    loop {
        skip_ws(&mut chars);
        match chars.peek()? {
            '}' => {
                chars.next();
                break;
            }
            ',' => {
                chars.next();
                continue;
            }
            '"' => {
                chars.next();
            }
            _ => return None,
        }
        let key = read_string(&mut chars)?;
        skip_ws(&mut chars);
        if chars.next()? != ':' {
            return None;
        }
        skip_ws(&mut chars);
        if chars.peek()? == &'"' {
            chars.next();
            let value = read_string(&mut chars)?;
            if key == "cv" {
                cv = Some(value);
            }
        } else {
            let mut digits = String::new();
            while matches!(chars.peek(), Some(c) if c.is_ascii_digit() || *c == '-') {
                digits.push(chars.next()?);
            }
            let value: usize = digits.parse().ok()?;
            match key.as_str() {
                "s" => start = Some(value),
                "e" => end = Some(value),
                _ => {}
            }
        }
    }
    Some((start?, end?, cv?))
}
