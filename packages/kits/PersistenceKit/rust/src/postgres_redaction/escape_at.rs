fn hex_value(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        b'A'..=b'F' => Some(digit - b'A' + 10),
        _ => None,
    }
}

pub(super) fn escape_at(bytes: &[u8], at: usize) -> Option<(u8, u8)> {
    if bytes.get(at) != Some(&b'%') {
        return None;
    }
    Some((hex_value(*bytes.get(at + 1)?)?, hex_value(*bytes.get(at + 2)?)?))
}
