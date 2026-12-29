//! `query_value`: one percent-decoded query-string value, and its decoder.

/// Extract a single query-string value by key from a raw `a=b&c=d` query.
/// Returns the percent-decoded value for `key`, or `None` if absent. Only the
/// first occurrence is honoured.
pub fn query_value(key: &str, query: &str) -> Option<String> {
    for pair in query.split('&') {
        let mut kv = pair.splitn(2, '=');
        let k = kv.next().unwrap_or("");
        if k == key {
            let raw = kv.next().unwrap_or("");
            return Some(percent_decode(raw));
        }
    }
    None
}

/// Minimal percent-decoder for query values (no external dep). Decodes `%XX` and
/// `+` → space, leaving invalid sequences verbatim.
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hi = (bytes[i + 1] as char).to_digit(16);
                let lo = (bytes[i + 2] as char).to_digit(16);
                match (hi, lo) {
                    (Some(h), Some(l)) => {
                        out.push((h * 16 + l) as u8);
                        i += 3;
                    }
                    _ => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
