// purge_sync_hook: the test hook that stands in for the purge's done/ sync (test builds only).

use std::cell::RefCell;
use std::fs::File;
use std::path::Path;

type Hook = Box<dyn Fn(&Path, &File)>;

thread_local! {
    static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
}

/// Run the installed hook on `path` and `file`; true when a hook ran, and
/// so performed the sync.
pub(super) fn sync(path: &Path, file: &File) -> bool {
    HOOK.with(|h| match h.borrow().as_ref() {
        Some(hook) => {
            hook(path, file);
            true
        }
        None => false,
    })
}

pub(super) fn with_hook<R>(hook: impl Fn(&Path, &File) + 'static, f: impl FnOnce() -> R) -> R {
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
