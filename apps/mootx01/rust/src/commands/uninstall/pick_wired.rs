use std::io::{BufRead, Write};

use crate::commands::prompt_select::prompt_select;
use crate::core::clients::McpClient;

pub(super) fn pick_wired(
    registry: &[McpClient],
    wired: Vec<McpClient>,
    yes: bool,
    interactive: bool,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> Vec<McpClient> {
    if yes || !interactive || wired.is_empty() {
        return wired;
    }
    let preselected: Vec<bool> = registry
        .iter()
        .map(|c| wired.iter().any(|w| w.id == c.id))
        .collect();
    prompt_select(registry, &preselected, " (wired)", input, output)
}
