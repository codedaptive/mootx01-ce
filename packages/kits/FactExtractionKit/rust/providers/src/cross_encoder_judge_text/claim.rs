use fact_extraction_kit::FactJudgeCandidate;

pub fn claim(candidate: &FactJudgeCandidate) -> String {
    let fields: Vec<String> = candidate
        .fields
        .iter()
        .map(|(k, v)| format!("{}: {}", python_ascii_json_string(k), python_ascii_json_string(v)))
        .collect();
    format!("{{\"fields\": {{{}}}, \"template\": {}}}", fields.join(", "), python_ascii_json_string(&candidate.template))
}

/// A JSON string as Python's `json.dumps(..., ensure_ascii=True)` writes it:
/// `"` and `\` escaped, `\b \f \n \r \t` by name, every other character
/// outside U+0020..=U+007E (U+007F included) as `\uxxxx` in lowercase hex, one
/// above U+FFFF as its UTF-16 surrogate pair.
fn python_ascii_json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ' '..='~' => out.push(c),
            c => {
                let mut units = [0u16; 2];
                for unit in c.encode_utf16(&mut units) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
        }
    }
    out.push('"');
    out
}
