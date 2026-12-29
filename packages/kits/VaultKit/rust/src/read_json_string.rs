//! `read_json_string`: one JSON string literal, escapes resolved.

/// Reads the JSON string literal that starts at byte `*pos` of `text` and moves
/// `*pos` past its closing quote. `None` when no well-formed literal starts
/// there, as RFC 8259 and Swift's manifest parser judge it: a raw control
/// character (below U+0020), an unknown escape, a non-hex `\u` digit and a lone
/// surrogate are refused.
pub(crate) fn read_json_string(text: &str, pos: &mut usize) -> Option<String> {
    if text.as_bytes().get(*pos) != Some(&b'"') {
        return None;
    }
    *pos += 1;
    let mut out = String::new();
    loop {
        let rest = text.get(*pos..)?;
        let run = rest.find(['"', '\\'])?;
        if rest.as_bytes()[..run].iter().any(|byte| *byte < 0x20) {
            return None;
        }
        out.push_str(&rest[..run]);
        *pos += run + 1;
        if rest.as_bytes().get(run) == Some(&b'"') {
            return Some(out);
        }
        out.push(escape(text, pos)?);
    }
}

/// The character an escape stands for; `*pos` is just past its `\`.
fn escape(text: &str, pos: &mut usize) -> Option<char> {
    let letter = *text.as_bytes().get(*pos)?;
    *pos += 1;
    match letter {
        b'"' => Some('"'),
        b'\\' => Some('\\'),
        b'/' => Some('/'),
        b'b' => Some('\u{08}'),
        b'f' => Some('\u{0C}'),
        b'n' => Some('\n'),
        b'r' => Some('\r'),
        b't' => Some('\t'),
        b'u' => unicode_escape(text, pos),
        _ => None,
    }
}

/// A `\uXXXX` escape, joined with the low half that follows a high surrogate.
fn unicode_escape(text: &str, pos: &mut usize) -> Option<char> {
    let first = hex4(text, pos)?;
    if !(0xD800..0xDC00).contains(&first) {
        return char::from_u32(first);
    }
    if text.get(*pos..*pos + 2)? != "\\u" {
        return None;
    }
    *pos += 2;
    let low = hex4(text, pos)?.checked_sub(0xDC00).filter(|offset| *offset < 0x400)?;
    char::from_u32(0x10000 + ((first - 0xD800) << 10) + low)
}

/// Four ASCII hex digits. Checked byte by byte first because
/// `u32::from_str_radix` would also take a leading `+`.
fn hex4(text: &str, pos: &mut usize) -> Option<u32> {
    let digits = text.get(*pos..*pos + 4).filter(|digits| digits.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
    *pos += 4;
    u32::from_str_radix(digits, 16).ok()
}
