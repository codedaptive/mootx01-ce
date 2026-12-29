//! `RowId`: the context-local 0-based row index.

/// Context-local 0-based row index. Module-scoped, so it does not collide
/// with `LocusKit.RowID` on the module surface.
pub type RowId = u32;
