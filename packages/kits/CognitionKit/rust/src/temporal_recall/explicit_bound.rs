//! Normalises an explicit from/to bound to the fixed ISO8601 second shape.

pub(super) fn explicit_bound(raw: &str, is_from: bool) -> Result<String, String> {
    // Every byte is checked against the template. Accepted bounds are therefore
    // ASCII, so the fixed byte slices downstream cannot split a character.
    fn matches_shape(s: &str, shape: &[u8]) -> bool {
        s.len() == shape.len()
            && s.bytes().zip(shape.iter()).all(|(c, &t)| {
                if t == b'9' { c.is_ascii_digit() } else { c == t }
            })
    }
    if matches_shape(raw, b"9999-99-99") {
        return Ok(format!(
            "{raw}{}", if is_from { "T00:00:00Z" } else { "T23:59:59Z" }));
    }
    if matches_shape(raw, b"9999-99-99T99:99:99Z") {
        return Ok(raw.to_string());
    }
    Err(format!(
        "temporal_recall: from/to must be YYYY-MM-DD or YYYY-MM-DDTHH:MM:SSZ; got '{raw}'"))
}
