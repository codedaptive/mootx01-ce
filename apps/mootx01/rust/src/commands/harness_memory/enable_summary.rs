use super::*;

pub(super) fn enable_summary(hook_path: &Path) -> String {
    format!(
        "\nHarness Memory Mode will make these changes:\n\
         \n  \
         1. ~/.claude/settings.json  — set \"autoMemoryEnabled\": false\n                              \
         — add a PreToolUse hook entry\n     \
         (backup written before edit)\n  \
         2. {}\n     \
         installed, made executable\n  \
         3. ~/.claude/CLAUDE.md  — append memory-governance block\n     \
         (created if absent)\n\
         \n\
         Project memory writes will be intercepted and filed in the MOOTx01 estate.\n\
         Disable with `mootx01 disable harness-memory` to reverse all changes.\n\
         \n",
        hook_path.display()
    )
}
