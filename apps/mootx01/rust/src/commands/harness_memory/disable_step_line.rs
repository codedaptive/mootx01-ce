use super::*;

pub(super) fn disable_step_line(step: HarnessStep, hook_path: &Path) -> String {
    match step {
        HarnessStep::Settings => {
            "  ✓ ~/.claude/settings.json restored (auto-memory re-enabled, hook removed)".to_string()
        }
        HarnessStep::Hook => format!("  ✓ hook removed: {}", hook_path.display()),
        HarnessStep::ClaudeMd => "  ✓ memory-governance block removed from ~/.claude/CLAUDE.md".to_string(),
    }
}
