/// Determine memory kind from filename.
///
/// `MEMORY.md` index files (any case) are filed as `"list"` (the estate treats
/// them as a structured index rather than prose). All other files are `"prose"`.
/// Case-insensitive to match Swift's `filename.lowercased == "memory.md"` path.
pub(super) fn memory_kind(filename: &str) -> &'static str {
    if filename.eq_ignore_ascii_case("MEMORY.md") { "list" } else { "prose" }
}
