use std::cell::RefCell;

thread_local! {
    static ROOT_REBUILD_STEP_PROBE: RefCell<Option<Box<dyn Fn()>>> = RefCell::new(None);
}

/// Binds (or with `None` clears) a probe the root-rebuild duty runs on this thread each time it asks the
/// foreground gate whether it may continue to the next container.
pub fn set_root_rebuild_step_probe(probe: Option<Box<dyn Fn()>>) {
    ROOT_REBUILD_STEP_PROBE.with(|slot| *slot.borrow_mut() = probe);
}

pub(super) fn run_root_rebuild_step_probe() {
    ROOT_REBUILD_STEP_PROBE.with(|slot| {
        if let Some(probe) = slot.borrow().as_ref() {
            probe();
        }
    });
}
