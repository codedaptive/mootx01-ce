//! Rewrites Hermes' `mcp_servers:` block; shared by the Hermes merges and removal.

use std::path::Path;

use super::merge_error::MergeError;

/// Rewrite the `mcp_servers:` block: drop any existing `  <server>:` entry
/// (with its more-indented children), then insert `replacement` immediately
/// after the `mcp_servers:` line (creating the section at EOF when absent).
/// `replacement: None` = removal. Everything else preserved verbatim.
pub(super) fn replacing_hermes_block(
    path: &Path,
    text: &str,
    server_name: &str,
    replacement: Option<&str>,
) -> Result<String, MergeError> {
    let lines: Vec<&str> = if text.is_empty() {
        Vec::new()
    } else {
        text.split('\n').collect()
    };

    // Locate the top-level `mcp_servers:` line; refuse flow style.
    let mut section_idx: Option<usize> = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some(after) = line.strip_prefix("mcp_servers:") {
            let after = after.trim();
            if !(after.is_empty() || after.starts_with('#')) {
                return Err(MergeError::MalformedConfig {
                    path: path.to_path_buf(),
                    detail: "the 'mcp_servers' key uses YAML flow style; \
                             add the mootx01 entry manually."
                        .into(),
                });
            }
            section_idx = Some(i);
            break;
        }
    }

    // Drop our existing entry (2-space key + >=4-space children), tracking
    // whether we are inside the mcp_servers section.
    let entry_header = format!("  {server_name}:");
    let mut output: Vec<String> = Vec::new();
    let mut in_section = false;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if Some(i) == section_idx {
            in_section = true;
        } else if in_section
            && !line.trim().is_empty()
            && !line.starts_with(' ')
            && !line.starts_with('#')
        {
            in_section = false; // next top-level key ends the section
        }
        if in_section && line.trim_end() == entry_header {
            i += 1;
            while i < lines.len() {
                let l = lines[i];
                if l.starts_with("    ") && !l.trim().is_empty() {
                    i += 1; // child of our entry
                } else {
                    break;
                }
            }
            continue;
        }
        output.push(line.to_string());
        i += 1;
    }

    if let Some(block) = replacement {
        match output.iter().position(|l| l.starts_with("mcp_servers:")) {
            Some(pos) => output.insert(pos + 1, block.to_string()),
            None => {
                while output.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
                    output.pop();
                }
                if !output.is_empty() {
                    output.push(String::new());
                }
                output.push("mcp_servers:".to_string());
                output.push(block.to_string());
            }
        }
    }

    let mut result = output.join("\n");
    if !result.ends_with('\n') {
        result.push('\n');
    }
    Ok(result)
}
