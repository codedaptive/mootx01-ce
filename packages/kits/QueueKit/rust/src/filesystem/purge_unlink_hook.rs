// purge_unlink_hook: the test hook run just before each purge unlink (test builds only).

use std::cell::RefCell;
use std::path::Path;

type Hook = Box<dyn Fn(&Path)>;

thread_local! {
    static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
}

pub(super) fn before_unlink(path: &Path) {
    HOOK.with(|h| {
        if let Some(hook) = h.borrow().as_ref() {
            hook(path);
        }
    });
}

pub(super) fn with_hook<R>(hook: impl Fn(&Path) + 'static, f: impl FnOnce() -> R) -> R {
    // Restore an enclosing hook even if the test panics.
    struct Restore(Option<Hook>);
    impl Drop for Restore {
        fn drop(&mut self) {
            HOOK.with(|h| *h.borrow_mut() = self.0.take());
        }
    }
    let _restore = Restore(HOOK.with(|h| h.borrow_mut().replace(Box::new(hook))));
    f()
}
