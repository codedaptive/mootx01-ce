#[cfg(feature = "test-seams")]
use std::cell::RefCell;

use crate::brain::foreground_gate::ForegroundGate;
#[cfg(feature = "test-seams")]
use crate::EstateCoordinator;

#[cfg(feature = "test-seams")]
thread_local! {
    static PROBE: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

#[cfg(feature = "test-seams")]
impl EstateCoordinator {
    pub fn set_fact_write_chunk_probe(probe: Option<Box<dyn Fn()>>) {
        PROBE.with(|slot| *slot.borrow_mut() = probe);
    }
}

pub(super) fn fact_write_gives_way(gate: Option<&ForegroundGate>) -> bool {
    let Some(gate) = gate else {
        return false;
    };
    #[cfg(feature = "test-seams")]
    PROBE.with(|slot| {
        if let Some(probe) = slot.borrow().as_ref() {
            probe();
        }
    });
    gate.is_busy()
}
