use super::*;

/// The keys whose value is an integer in some canonical payload object.
/// Their value must be a plain integer literal that fits in Int64: every
/// writer writes one, and both decoders read it exactly, whereas a fraction or
/// exponent form is read differently by Swift's decoder and by serde.
const INTEGER_KEYS: [&str; 8] = ["assertionKind", "payloadVersion", "payload_version", "bit", "start", "end",
    "startUtf8Byte", "endUtf8Byte"];

/// The longest number token the recogniser accepts, in bytes. Every writer
/// emits at most about 25.
const MAXIMUM_NUMBER_BYTES: usize = 1024;
/// The largest magnitude a number may have.
const MAXIMUM_NUMBER_MAGNITUDE: f64 = 1e308;

impl Recogniser<'_> {
    /// A string, returned unescaped.
    pub(super) fn string(&mut self) -> Option<String> {
        self.index += 1;
        let mut out = String::new();
        let mut pending_high: Option<u32> = None;
        loop {
            let byte = self.peek()?;
            if pending_high.is_some() && byte != b'\\' { return None; }
            match byte {
                b'"' => { self.index += 1; return Some(out); }
                0x00..=0x1F => return None,
                b'\\' => {
                    let escape = *self.bytes.get(self.index + 1)?;
                    self.index += 2;
                    if pending_high.is_some() && escape != b'u' { return None; }
                    match escape {
                        b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'), b'f' => out.push('\u{c}'), b'n' => out.push('\n'),
                        b'r' => out.push('\r'), b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(self.bytes.get(self.index..self.index + 4)?).ok()?;
                            if !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
                            let unit = u32::from_str_radix(hex, 16).ok()?;
                            self.index += 4;
                            match (pending_high.take(), unit) {
                                (Some(high), 0xDC00..=0xDFFF) => out.push(char::from_u32(0x10000 + ((high - 0xD800) << 10) + (unit - 0xDC00))?),
                                (Some(_), _) => return None,
                                (None, 0xD800..=0xDBFF) => pending_high = Some(unit),
                                (None, 0xDC00..=0xDFFF) => return None,
                                (None, scalar) => out.push(char::from_u32(scalar)?),
                            }
                        }
                        _ => return None,
                    }
                }
                _ => {
                    // The text is valid UTF-8 and `index` is on a character boundary.
                    let character = self.text.get(self.index..)?.chars().next()?;
                    out.push(character);
                    self.index += character.len_utf8();
                }
            }
        }
    }

    /// A number, by the RFC 8259 grammar, with the shared numeric rules.
    pub(super) fn number(&mut self, key: Option<&str>) -> Option<()> {
        let start = self.index;
        let digits = |parser: &mut Self| { let from = parser.index; while matches!(parser.peek(), Some(b'0'..=b'9')) { parser.index += 1; } parser.index - from };
        if self.peek() == Some(b'-') { self.index += 1; }
        match self.peek()? {
            b'0' => self.index += 1,
            b'1'..=b'9' => { digits(self); }
            _ => return None,
        }
        let mut integer = true;
        if self.peek() == Some(b'.') { self.index += 1; integer = false; if digits(self) == 0 { return None; } }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.index += 1; integer = false;
            if matches!(self.peek(), Some(b'+' | b'-')) { self.index += 1; }
            if digits(self) == 0 { return None; }
        }
        // Only a token of at most MAXIMUM_NUMBER_BYTES is parsed. Swift's
        // `Double(String)` refuses text over 16,384 bytes and Rust's parser does
        // not, so the smaller bound keeps both decoders on the same tokens. The
        // bound also caps parse cost.
        if self.index - start > MAXIMUM_NUMBER_BYTES { return None; }
        let token = std::str::from_utf8(&self.bytes[start..self.index]).ok()?;
        let value: f64 = token.parse().ok()?;
        let mut parts = token.split(['e', 'E']);
        let mantissa_nonzero = parts.next()?.bytes().any(|b| matches!(b, b'1'..=b'9'));
        let has_exponent = parts.next().is_some();
        // Swift's decoder and serde disagree near the largest double and on a
        // zero written with an exponent, so both are refused everywhere.
        if !value.is_finite() || value.abs() > MAXIMUM_NUMBER_MAGNITUDE
            || (value == 0.0 && (mantissa_nonzero || has_exponent || token.starts_with('-'))) { return None; }
        if key.is_some_and(|key| INTEGER_KEYS.contains(&key)) && (!integer || token.parse::<i64>().is_err()) {
            return None;
        }
        Some(())
    }
}
