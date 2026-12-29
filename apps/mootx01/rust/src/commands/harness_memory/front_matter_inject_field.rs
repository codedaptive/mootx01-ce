use super::*;

/// Inject the line `  <key>: <value>` into a file's YAML front matter
/// `metadata:` mapping.
///
/// Line-based, `\n` only. Three cases:
///   1. A block is present (first line `---`, a later line exactly `---`) and
///      a line exactly `metadata:` exists inside it: insert
///      `  <key>: <value>` immediately after that `metadata:` line.
///   2. A block is present without `metadata:`: insert the two lines
///      `metadata:` and `  <key>: <value>` immediately before the
///      closing `---`.
///   3. No block (MEMORY.md, or any file without front matter): prepend the
///      three-line header `---\nmetadata:\n  <key>: <value>\n---\n`.
///
/// `front_matter_strip_field` with the same key is the exact byte inverse.
pub fn front_matter_inject_field(content: &str, key: &str, value: &str) -> String {
    let id_line = format!("  {key}: {value}");
    if let Some(rest) = content.strip_prefix("---\n") {
        let lines: Vec<&str> = rest.split('\n').collect();
        if let Some(close) = lines.iter().position(|l| *l == "---") {
            let mut out = String::from("---\n");
            match lines[..close].iter().position(|l| *l == "metadata:") {
                Some(meta) => {
                    for (i, line) in lines[..close].iter().enumerate() {
                        out.push_str(line);
                        out.push('\n');
                        if i == meta {
                            out.push_str(&id_line);
                            out.push('\n');
                        }
                    }
                }
                None => {
                    for line in &lines[..close] {
                        out.push_str(line);
                        out.push('\n');
                    }
                    out.push_str("metadata:\n");
                    out.push_str(&id_line);
                    out.push('\n');
                }
            }
            // Closing fence and body, byte-exact.
            out.push_str(&rest[line_offset(rest, close)..]);
            return out;
        }
    }
    format!("---\nmetadata:\n{id_line}\n---\n{content}")
}
