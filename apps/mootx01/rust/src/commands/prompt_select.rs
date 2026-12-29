use std::io::{BufRead, Write};

use crate::core::clients::McpClient;
use super::read_answer_line::read_answer_line;

pub(crate) fn prompt_select(
    registry: &[McpClient],
    preselected: &[bool],
    tag: &str,
    input: &mut impl BufRead,
    output: &mut impl Write,
) -> Vec<McpClient> {
    let mut selected = preselected.to_vec();
    loop {
        let _ = writeln!(output, "Select agents to configure (numbers toggle, 'a' all, enter confirms):");
        for (i, c) in registry.iter().enumerate() {
            let mark = if selected[i] { "x" } else { " " };
            let det = if preselected[i] { tag } else { "" };
            let _ = writeln!(output, "  {:2}. [{mark}] {}{det}", i + 1, c.display_name);
        }
        let _ = write!(output, "> ");
        let _ = output.flush();
        let text = read_answer_line(input);
        let line = text.trim();
        if line.is_empty() {
            return registry
                .iter()
                .zip(&selected)
                .filter(|(_, s)| **s)
                .map(|(c, _)| c.clone())
                .collect();
        }
        if line.eq_ignore_ascii_case("a") {
            selected.iter_mut().for_each(|s| *s = true);
            continue;
        }
        for tok in line.split(|ch: char| ch == ',' || ch.is_whitespace()) {
            if let Ok(n) = tok.parse::<usize>() {
                if (1..=registry.len()).contains(&n) {
                    selected[n - 1] = !selected[n - 1];
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "prompt_select_tests.rs"]
mod tests;
