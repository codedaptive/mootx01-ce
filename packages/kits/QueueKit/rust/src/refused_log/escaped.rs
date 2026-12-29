// escaped: a name as a QueueKit stderr line writes it (SPEC B-6, R-68).

/// `name` as a line writes it: each Unicode scalar in `A-Z a-z 0-9 . _ -` as
/// itself, any other as `\u{hex}` (lowercase hex, no padding). The same rule
/// as Swift `RefusedJobLog.escapedName`, so a file name or stored id holding a
/// newline or forged text cannot write a second line, and both ports print a
/// name the same way.
pub(crate) fn escaped(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '.' | '_' | '-' => out.push(c),
            _ => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
        }
    }
    out
}
