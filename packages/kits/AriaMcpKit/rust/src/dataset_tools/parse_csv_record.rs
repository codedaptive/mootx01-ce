//! `parse_csv_record`: one RFC-4180 CSV record to its field strings.

/// Parse one CSV record (line) into an array of field strings.
///
/// Handles RFC-4180 quoting: a field wrapped in double-quotes may contain
/// commas, newlines, and escaped double-quotes (two consecutive double-quotes
/// represent one literal double-quote). Each field is trimmed of Unicode
/// White_Space after quote handling (`str::trim`), so a quoted field's leading
/// and trailing whitespace is removed too.
pub(super) fn parse_csv_record(line: &str) -> Vec<String> {
    let mut fields: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if in_quotes {
            if ch == '"' {
                // Double double-quote → one literal double-quote.
                if i + 1 < chars.len() && chars[i + 1] == '"' {
                    current.push('"');
                    i += 2;
                    continue;
                } else {
                    in_quotes = false;
                    i += 1;
                }
            } else {
                current.push(ch);
                i += 1;
            }
        } else {
            if ch == '"' {
                in_quotes = true;
                i += 1;
            } else if ch == ',' {
                fields.push(current.trim().to_string());
                current = String::new();
                i += 1;
            } else {
                current.push(ch);
                i += 1;
            }
        }
    }
    fields.push(current.trim().to_string());
    fields
}
