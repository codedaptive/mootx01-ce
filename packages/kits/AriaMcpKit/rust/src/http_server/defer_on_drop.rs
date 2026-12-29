//! [`defer_on_drop`]: wraps a closure in an [`OnDrop`] guard.

use super::on_drop::OnDrop;

/// Returns a guard that runs `f` when it is dropped. Bind it to a named `let`
/// variable; `OnDrop` says why.
pub(super) fn defer_on_drop<F: FnOnce()>(f: F) -> OnDrop<F> {
    OnDrop(Some(f))
}
