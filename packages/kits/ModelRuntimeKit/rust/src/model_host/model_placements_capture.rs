use std::cell::RefCell;
use super::{ModelPlacement, ModelPlacements};

thread_local! {
    /// The placements recorded inside this thread's innermost `capturing`
    /// scope, in any `ModelPlacements`; `None` outside every scope.
    static CAPTURE: RefCell<Option<Vec<ModelPlacement>>> = const { RefCell::new(None) };
}

/// Puts the enclosing scope back when a `capturing` scope ends, by return or
/// by panic, so a panicking body leaves no scope behind.
struct Scope {
    enclosing: Option<Vec<ModelPlacement>>,
}

impl Drop for Scope {
    fn drop(&mut self) {
        let enclosing = self.enclosing.take();
        CAPTURE.with(|capture| *capture.borrow_mut() = enclosing);
    }
}

impl ModelPlacements {
    /// Runs `body` in a capture scope and returns its value with the
    /// placements recorded inside it, oldest first. Only this thread records
    /// into the scope, so loads running meanwhile on other threads are not
    /// captured. When the scope is nested, its placements also reach the
    /// enclosing scope whenever `body` returns, whatever it returns (an `Err`
    /// included); a panicking body passes none on. Swift twin:
    /// `ModelPlacements.capturing`.
    pub(crate) fn capturing<T>(body: impl FnOnce() -> T) -> (T, Vec<ModelPlacement>) {
        let mut scope = Scope { enclosing: CAPTURE.with(|capture| capture.borrow_mut().replace(Vec::new())) };
        let value = body();
        let placements = CAPTURE.with(|capture| capture.borrow_mut().take()).unwrap_or_default();
        if let Some(enclosing) = scope.enclosing.as_mut() {
            enclosing.extend(placements.iter().cloned());
        }
        drop(scope);
        (value, placements)
    }
}

/// Hands `placement` to the current thread's capture scope, if any. A record
/// made while the thread's locals are being torn down has no scope to reach.
pub(super) fn capture(placement: &ModelPlacement) {
    let _ = CAPTURE.try_with(|capture| {
        if let Some(scope) = capture.borrow_mut().as_mut() {
            scope.push(placement.clone());
        }
    });
}
