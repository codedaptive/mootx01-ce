use std::io::{self, Write};

use crate::commands::read_answer_line::read_answer_line;
use crate::core::depth::InstallDepth;

pub(super) fn prompt_depth() -> InstallDepth {
    println!();
    println!("Integration depth?");
    println!("  1) Server only      — MCP tools (moot_*)");
    println!("  2) Server + Skills  — tools + mootx01-memory skill (auto-loads)");
    println!("  3) Full Plugin      — native plugin per tool                 [default]");
    print!("Choice [3]: ");
    let _ = io::stdout().flush();
    let line = read_answer_line(&mut io::stdin().lock());
    match line.trim() {
        "1" => InstallDepth::Server,
        "2" => InstallDepth::Skills,
        "3" => InstallDepth::Plugin,
        _ => InstallDepth::DEFAULT,
    }
}
