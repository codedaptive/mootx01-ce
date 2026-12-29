// tap: the thread-local capture of QueueKit's stderr lines, for the crate's own tests.

use std::cell::RefCell;

thread_local! {
    static LINES: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

pub(super) fn record(line: &str) {
    LINES.with(|l| {
        if let Some(v) = l.borrow_mut().as_mut() {
            v.push(line.to_string());
        }
    });
}

/// Run `f` and return its result with every line written on this thread
/// while it ran, `[QueueKit]` prefix included.
pub(crate) fn capture<R>(f: impl FnOnce() -> R) -> (R, Vec<String>) {
    let outer = LINES.with(|l| l.borrow_mut().replace(Vec::new()));
    let r = f();
    let lines = LINES.with(|l| std::mem::replace(&mut *l.borrow_mut(), outer)).unwrap_or_default();
    (r, lines)
}
