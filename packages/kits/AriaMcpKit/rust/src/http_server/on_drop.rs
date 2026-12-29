//! [`OnDrop`]: the guard [`super::defer_on_drop::defer_on_drop`] returns.

/// A trivial RAII guard that runs a closure on drop. The guard MUST be bound to
/// a named `let` variable (e.g. `let _guard = defer_on_drop(...)`) to defer
/// until the enclosing block exits. An unbound call (`defer_on_drop(...);`)
/// drops the guard immediately at the end of the statement.
pub(super) struct OnDrop<F: FnOnce()>(pub(super) Option<F>);
