// DEFAULT_DOOR: the door that writes the configured log file itself.

/// The door that writes the configured file itself; every other door writes
/// a sibling file whose name carries the door as a prefix.
pub(crate) const DEFAULT_DOOR: &str = "memory_search";
