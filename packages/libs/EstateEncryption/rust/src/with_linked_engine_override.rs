//! Runs a body with a test-only linked engine in place of the live link.

use crate::{LINKED_ENGINE_OVERRIDE, LinkedEngine};

/// Runs `body` with `engine` in place of the live link. The previous override, if
/// any, is restored when `body` returns or unwinds: a drop guard holds it, so a
/// panic inside `body` cannot leave an override set for the next test on the thread.
#[cfg(test)]
pub(crate) fn with_linked_engine_override<T>(engine: LinkedEngine, body: impl FnOnce() -> T) -> T {
    struct Restore(Option<LinkedEngine>);

    impl Drop for Restore {
        fn drop(&mut self) {
            let previous = self.0.take();
            LINKED_ENGINE_OVERRIDE.with(|cell| *cell.borrow_mut() = previous);
        }
    }

    let previous = LINKED_ENGINE_OVERRIDE.with(|cell| cell.replace(Some(engine)));
    let _restore = Restore(previous);
    body()
}
