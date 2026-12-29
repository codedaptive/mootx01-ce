pub(super) const SENTINEL_BEGIN: &str = "<!-- mootx01:harness-memory:begin -->";

pub(super) const SENTINEL_END: &str = "<!-- mootx01:harness-memory:end -->";

/// Teaching block merged into `~/.claude/CLAUDE.md` while Harness Memory Mode
/// is active. Marks memory governance up-front so the agent learns the correct
/// MCP verbs at session start rather than discovering the hook at write time.
///
/// The hook (hook-capture) is the in-the-moment corrector; this block is the
/// up-front teacher. Hook fire-rate decaying over time is the signal the
/// teaching works.
///
/// Pinned by a test: the text must stay byte-identical to the Swift copy, which
/// is canonical.
pub(super) const SENTINEL_CONTENT: &str = "\n\
# Memory Governance — MOOTx01 Harness Memory Mode\n\
\n\
File memories with `moot_file_memory` (location: `harness/<project>/<name>`) and recall\n\
them with `moot_memory_search` / `moot_recall_*`. Do NOT write markdown files to\n\
`~/.claude/projects/*/memory/` — those writes are intercepted and routed to the estate.\n\
\n\
The estate provides semantic recall, temporal grading, contradiction hunting, and\n\
cross-session linking that the flat project-memory directory never had.\n";
