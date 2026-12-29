//! `array_json_text`: the JSON text an array value binds as, with its float and string writers.

use super::*;

/// The JSON text an array binds as, byte-identical to the reference encoding
/// (Foundation `JSONSerialization` on Darwin):
/// - null, bool, int and bitmap as JSON literals;
/// - a finite float as C `%.17g` ([`json_double`]), a non-finite one as null;
/// - text as a JSON string escaped as `JSONSerialization` escapes it
///   ([`json_string`]);
/// - a UUID as its uppercase hyphenated string;
/// - a timestamp as the shared text writer's `format_iso8601` (SPEC I-3);
/// - blob, json, hlc, fingerprint and nested array elements as null.
///
/// Compact: no whitespace between elements.
pub(super) fn array_json_text(values: &[TypedValue]) -> String {
    let mut out = String::from("[");
    for (i, v) in values.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        match v {
            TypedValue::Null => out.push_str("null"),
            TypedValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            TypedValue::Int(n) | TypedValue::Bitmap(n) => out.push_str(&n.to_string()),
            TypedValue::Float(f) if f.is_finite() => out.push_str(&json_double(*f)),
            TypedValue::Text(t) => json_string(t, &mut out),
            TypedValue::Uuid(u) => json_string(&u.to_string().to_uppercase(), &mut out),
            TypedValue::Timestamp(ms) => json_string(&format_iso8601(*ms), &mut out),
            _ => out.push_str("null"),
        }
    }
    out.push(']');
    out
}

/// A finite f64 as C `printf("%.17g")`, the form `JSONSerialization` writes:
/// 17 significant digits, correctly rounded (half to even on the exact binary
/// value, as `{:.16e}` and Darwin's printf both do); fixed notation when the
/// decimal exponent X satisfies -4 <= X < 17, otherwise `d.ddde+XX` with at
/// least two exponent digits; trailing fraction zeros and a bare point
/// dropped. So 0.1 is `0.10000000000000001`, 1e20 is `1e+20`, -0.0 is `-0`.
fn json_double(f: f64) -> String {
    let sci = format!("{:.16e}", f.abs());
    let (mantissa, exp) = sci.split_once('e').expect("{:e} always has an exponent");
    let exp: i32 = exp.parse().expect("{:e} exponent is an integer");
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let trim = |s: String| -> String {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s
        }
    };
    let body = if !(-4..17).contains(&exp) {
        let m = trim(format!("{}.{}", &digits[..1], &digits[1..]));
        format!("{}e{}{:02}", m, if exp < 0 { '-' } else { '+' }, exp.abs())
    } else if exp >= 0 {
        let point = exp as usize + 1;
        trim(format!("{}.{}", &digits[..point], &digits[point..]))
    } else {
        trim(format!("0.{}{}", "0".repeat((-exp - 1) as usize), digits))
    };
    if f.is_sign_negative() { format!("-{body}") } else { body }
}

/// Append `s` as a JSON string escaped as `JSONSerialization` escapes it:
/// `\"`, `\\` and `\/`; `\b`, `\f`, `\n`, `\r`, `\t`; any other control
/// character below U+0020 as `\u00xx` (lowercase hex). DEL and every
/// non-ASCII scalar are written raw as UTF-8.
fn json_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '/' => out.push_str("\\/"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}
