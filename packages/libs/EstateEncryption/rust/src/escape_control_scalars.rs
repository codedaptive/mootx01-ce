use crate::is_escaped_scalar;

pub(crate) fn escape_control_scalars(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if is_escaped_scalar(ch) {
            out.extend(ch.escape_unicode());
        } else {
            out.push(ch);
        }
    }
    out
}
