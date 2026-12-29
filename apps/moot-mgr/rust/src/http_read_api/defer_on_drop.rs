//! `defer_on_drop` and its `OnDrop` guard: run a closure when the guard drops.

/// RAII guard that runs a closure on drop. Used to guarantee slot release even
/// when the connection handler panics, times out, or returns early. MUST be
/// bound to a named `let` variable so the drop is deferred to end-of-scope.
pub(super) struct OnDrop<F: FnOnce()>(Option<F>);
impl<F: FnOnce()> Drop for OnDrop<F> {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f();
        }
    }
}
pub(super) fn defer_on_drop<F: FnOnce()>(f: F) -> OnDrop<F> {
    OnDrop(Some(f))
}
