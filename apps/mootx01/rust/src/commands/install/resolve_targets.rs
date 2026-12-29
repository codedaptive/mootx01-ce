use std::io::{BufRead, Write};
use std::path::Path;

use crate::commands::prompt_select::prompt_select;
use crate::core::clients::McpClient;

pub(crate) fn resolve_targets(
    registry: &[McpClient],
    target: Option<Vec<String>>,
    yes: bool,
    interactive: bool,
    home: &Path,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> Result<Vec<McpClient>, String> {
    if let Some(ids) = target {
        let mut out = Vec::new();
        for id in &ids {
            match registry.iter().find(|c| c.id == id) {
                Some(c) => out.push(c.clone()),
                None => {
                    let known: Vec<&str> = registry.iter().map(|c| c.id).collect();
                    return Err(format!(
                        "Unknown client id '{id}'. Known ids: {}.",
                        known.join(", ")
                    ));
                }
            }
        }
        return Ok(out);
    }
    if yes || !interactive {
        return Ok(registry.iter().filter(|c| c.detected(home)).cloned().collect());
    }
    Ok(prompt_select(
        registry,
        &registry.iter().map(|c| c.detected(home)).collect::<Vec<_>>(),
        " (detected)",
        input,
        output,
    ))
}
