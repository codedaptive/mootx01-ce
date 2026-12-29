use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use crate::commands::harness_memory::{remove_harness_state, HarnessStepFailure};

pub(super) fn teardown(home: &Path, full_uninstall: bool, out: &mut dyn Write, removal: impl FnOnce() -> ExitCode) -> ExitCode {
    if full_uninstall {
        match remove_harness_state(home) {
            Ok(true) => {
                let _ = writeln!(out, "  ✓ Removed harness-memory hook and settings.");
            }
            Ok(false) => {}
            Err(f) => {
                let _ = writeln!(out, "  ✗ harness-memory: {}", failure_line(&f));
                return ExitCode::FAILURE;
            }
        }
    }
    removal()
}

fn failure_line(f: &HarnessStepFailure) -> String {
    let done: Vec<&str> = [
        (f.settings_restored, "~/.claude/settings.json restored"),
        (f.hook_removed, "hook removed"),
    ]
    .into_iter()
    .filter_map(|(made, change)| made.then_some(change))
    .collect();
    if done.is_empty() {
        return format!("{f}; nothing was removed.");
    }
    format!("{f}; {}; nothing else was removed.", done.join(" and "))
}
