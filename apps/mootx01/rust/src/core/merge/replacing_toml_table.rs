//! A TOML text with one table replaced.

use super::removing_toml_table_lines::removing_toml_table_lines;

/// Return `text` with the table named by `header` (and any child subtables)
/// removed and `new_table` appended at the end — exact port of the Swift
/// `replacingTOMLTable` (line-based, preserves everything else verbatim,
/// trailing blanks trimmed so the appended table is separated by exactly one
/// blank line).
pub fn replacing_toml_table(text: &str, header: &str, new_table: &str) -> String {
    let mut output = removing_toml_table_lines(text, header);
    while output
        .last()
        .map(|l| l.trim().is_empty())
        .unwrap_or(false)
    {
        output.pop();
    }
    let mut result = output.join("\n");
    if !result.is_empty() {
        result.push_str("\n\n");
    }
    result.push_str(new_table);
    result.push('\n');
    result
}

#[cfg(test)]
#[path = "replacing_toml_table_tests.rs"]
mod tests;
