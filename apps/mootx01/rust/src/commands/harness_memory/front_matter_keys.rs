/// Front-matter key that carries the estate memory id on a restored file.
///
/// Nested under `metadata:` with a two-space indent, matching the shape of
/// the `metadata:` mapping that Claude Code memory files already carry.
pub(super) const FRONT_MATTER_ID_KEY: &str = "moot_memory_id";

/// Front-matter key that marks a `MEMORY.md` written by `regenerate_memory_index`
/// rather than captured from the estate or authored by hand. `ingest_project`
/// discards a marked index instead of filing it, so a disable → enable cycle
/// never adds an estate row for a slug that has no captured index.
pub const FRONT_MATTER_GENERATED_INDEX_KEY: &str = "moot_generated_index";
