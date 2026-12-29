//! `ADDITIVE_WRITE_TOOLS`: the tools that only create new content.

/// Additive-unconfirmed writes: create NEW content; nothing already
/// committed is changed, moved, or removed. Same risk class as a read from
/// the user's perspective — undoable by withdrawing/retiring the new row,
/// never a mutation of prior state.
pub const ADDITIVE_WRITE_TOOLS: &[&str] =
    &["moot_file_memory", "moot_file_fact", "moot_write_journal", "moot_link_memories"];
