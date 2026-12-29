use crate::timestamp::format_iso8601;
use crate::types::TypedValue;

pub(crate) fn sqlite_integer_cast(value: &TypedValue) -> Option<i64> {
    match value {
        TypedValue::Null => None,
        TypedValue::Int(i) | TypedValue::Bitmap(i) => Some(*i),
        TypedValue::Bool(b) => Some(i64::from(*b)),
        TypedValue::Hlc(h) => Some(h.packed() as i64),
        TypedValue::Float(f) if f.is_nan() => None,
        TypedValue::Float(f) => Some(*f as i64),
        TypedValue::Text(s) => Some(leading_integer(s.as_bytes())),
        TypedValue::Blob(b) | TypedValue::Json(b) => Some(leading_integer(b)),
        TypedValue::Fingerprint(fp) => Some(leading_integer(&fp.wire_bytes())),
        TypedValue::Uuid(u) => Some(leading_integer(u.to_string().as_bytes())),
        TypedValue::Timestamp(ms) => Some(leading_integer(format_iso8601(*ms).as_bytes())),
        TypedValue::Array(_) => Some(0),
    }
}

fn leading_integer(bytes: &[u8]) -> i64 {
    let mut rest = bytes
        .iter()
        .skip_while(|b| matches!(b, b' ' | b'\t'..=b'\r'))
        .peekable();
    let negative = rest.next_if(|b| matches!(b, b'-' | b'+')) == Some(&b'-');
    let magnitude = rest
        .take_while(|b| b.is_ascii_digit())
        .fold(0u64, |m, d| m.saturating_mul(10).saturating_add(u64::from(d - b'0')));
    let signed = if negative { -i128::from(magnitude) } else { i128::from(magnitude) };
    i64::try_from(signed).unwrap_or(if negative { i64::MIN } else { i64::MAX })
}

#[cfg(test)]
#[path = "sqlite_integer_cast_tests.rs"]
mod tests;
