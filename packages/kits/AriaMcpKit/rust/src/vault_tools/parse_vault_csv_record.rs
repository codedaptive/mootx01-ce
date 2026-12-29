/// RFC-4180 CSV record parser. Returns field values with surrounding quotes
/// stripped and embedded `""` unescaped to `"`. Each field is trimmed of
/// Unicode White_Space after quote handling (`str::trim`), so a quoted field's
/// leading and trailing whitespace is removed too. Mirrors `parse_csv_record`
/// in `dataset_tools.rs`.
pub(super) fn parse_vault_csv_record(line: &str) -> Vec<String> {
    let mut fields: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if in_quotes {
            if ch == '"' {
                if i + 1 < chars.len() && chars[i + 1] == '"' {
                    current.push('"');
                    i += 2;
                } else {
                    in_quotes = false;
                    i += 1;
                }
            } else {
                current.push(ch);
                i += 1;
            }
        } else if ch == '"' {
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
    fields.push(current.trim().to_string());
    fields
}
