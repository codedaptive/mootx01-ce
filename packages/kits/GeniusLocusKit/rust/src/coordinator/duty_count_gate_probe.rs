#[cfg(feature = "test-seams")]
use std::cell::RefCell;

use super::*;

#[cfg(feature = "test-seams")]
thread_local! {
    static PROBE: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

impl EstateCoordinator {
    /// Test seam: a call made on this thread at the top of each room a duty count walks, before the gate is read.
    #[cfg(feature = "test-seams")]
    pub fn set_duty_count_probe(probe: Option<Box<dyn Fn()>>) {
        PROBE.with(|slot| *slot.borrow_mut() = probe);
    }

    pub(crate) fn duty_count_gives_way(&self) -> bool {
        #[cfg(feature = "test-seams")]
        PROBE.with(|slot| {
            if let Some(probe) = slot.borrow().as_ref() {
                probe();
            }
        });
        self.foreground_gate.is_busy()
    }
}
