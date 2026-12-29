// parse_by_door_word: reads a by-door word as the manifest stores it.

/// Parse a by-door word as the manifest stores it: a decimal Int64, or `0x`
/// followed by up to sixteen hex digits read as the word's 64-bit pattern;
/// anything else is `None`.
pub fn parse_by_door_word(raw: &str) -> Option<i64> {
    let text = raw.trim();
    if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        if hex.is_empty() || hex.len() > 16 { return None; }
        return u64::from_str_radix(hex, 16).ok().map(|v| v as i64);
    }
    text.parse::<i64>().ok()
}
