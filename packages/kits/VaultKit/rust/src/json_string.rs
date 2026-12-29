//! `json_string`: the minimal JSON string encoder for receipt fields.

/// Minimal JSON string encoder (RFC 8259 escaping) for receipt fields that
/// carry filesystem paths and seed names, shared by the VaultBridge,
/// JsonImportBridge and PalaceBridge receipts. Escapes the quote, the
/// backslash, `\n`, `\t` and `\r`, and every other control character below
/// 0x20 as `\u00XX` in lowercase hex; every other character is written
/// unchanged.
pub(crate) fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
#[path = "json_string_tests.rs"]
mod tests;
