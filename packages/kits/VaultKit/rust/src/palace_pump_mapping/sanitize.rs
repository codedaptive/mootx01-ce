/// Sanitize one path component into a MemPalace-safe identifier fragment:
/// trim, keep alphanumerics + `_`/`-`, collapse other runs to a single
/// hyphen, drop a trailing hyphen. Returns "" when nothing survives.
pub fn sanitize(raw: &str) -> String {
    let mut out = String::new();
    let mut last_was_hyphen = false;
    for ch in raw.trim().chars() {
        if ch.is_alphanumeric() {
            out.push(ch);
            last_was_hyphen = false;
        } else if ch == '_' || ch == '-' {
            out.push(ch);
            last_was_hyphen = ch == '-';
        } else if !last_was_hyphen && !out.is_empty() {
            out.push('-');
            last_was_hyphen = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}
