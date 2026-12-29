//! `InMemoryDrawerStore`: the public in-memory newtype over `DrawerStoreCore`.
use super::*;

// ---------------------------------------------------------------------------
// InMemoryDrawerStore — thin public newtype for the in-memory backend
// ---------------------------------------------------------------------------

/// Public newtype fronting `DrawerStoreCore` over an `InMemoryStorage`
/// backend.
///
/// This is what every construction site that wants an in-memory estate
/// names.  The backend (`InMemoryStorage`) is allocated by `new`, making the
/// backend identity visible at the type level rather than buried in a
/// runtime argument.
///
/// Symmetric with the `SqliteDrawerStore` and `PostgresDrawerStore` newtypes:
/// each newtype names its backend, constructs it, and delegates every
/// `DrawerStore` method to the shared `DrawerStoreCore`.
pub struct InMemoryDrawerStore {
    pub(super) inner: DrawerStoreCore,
}
