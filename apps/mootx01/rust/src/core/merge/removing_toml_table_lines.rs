//! The lines of a TOML text without one table, shared by replace and remove.

pub(super) fn removing_toml_table_lines<'a>(text: &'a str, header: &str) -> Vec<&'a str> {
    // header "[mcp_servers.mootx01]"; child prefix "[mcp_servers.mootx01."
    let child_prefix = format!("{}.", &header[..header.len() - 1]);
    let lines: Vec<&str> = if text.is_empty() {
        Vec::new()
    } else {
        text.split('\n').collect()
    };
    let mut output = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed == header || trimmed.starts_with(&child_prefix) {
            // Skip this table's header and body up to the next unrelated
            // table header or EOF; child subtables mid-skip are consumed too.
            i += 1;
            while i < lines.len() {
                let t = lines[i].trim();
                if t.starts_with('[') && t != header && !t.starts_with(&child_prefix) {
                    break;
                }
                i += 1;
            }
            continue;
        }
        output.push(lines[i]);
        i += 1;
    }
    output
}
