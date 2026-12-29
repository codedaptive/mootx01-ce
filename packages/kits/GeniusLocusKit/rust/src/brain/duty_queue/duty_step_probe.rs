use std::cell::RefCell;

thread_local! {
    static DUTY_STEP_PROBE: RefCell<Option<Box<dyn Fn()>>> = RefCell::new(None);
}

pub fn set_duty_step_probe(probe: Option<Box<dyn Fn()>>) {
    DUTY_STEP_PROBE.with(|slot| *slot.borrow_mut() = probe);
}

pub(super) fn run_duty_step_probe() {
    DUTY_STEP_PROBE.with(|slot| {
        if let Some(probe) = slot.borrow().as_ref() {
            probe();
        }
    });
}
