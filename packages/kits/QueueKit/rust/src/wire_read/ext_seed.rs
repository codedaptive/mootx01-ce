// ExtSeed: one extension value's reader, with its coding path length.

/// One extension value at coding path length `path` (the `extensions`
/// object itself is 1).
pub(super) struct ExtSeed {
    pub(super) path: usize,
}
