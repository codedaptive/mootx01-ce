//! `VaultProgress`, the progress callback type for vault import and export.

/// Progress callback for vault import/export operations.
///
/// Called every 100 items and at the final item with `(processed, total)`.
/// For operations with fewer than 100 notes, called once at completion.
/// Must be `Send + Sync` so it can be passed across thread boundaries.
pub type VaultProgress<'a> = dyn Fn(usize, usize) + Send + Sync + 'a;
