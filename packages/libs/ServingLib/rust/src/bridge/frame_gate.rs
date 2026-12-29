use std::sync::Arc;

use crate::gate::FifoSlots;

#[derive(Debug)]
pub struct FrameGate {
    slots: FifoSlots,
}

impl FrameGate {
    pub fn new(max_in_flight: usize) -> Arc<FrameGate> {
        Arc::new(FrameGate { slots: FifoSlots::new(max_in_flight) })
    }

    pub fn acquire(&self) {
        self.slots.acquire();
    }

    pub fn release(&self) {
        self.slots.release();
    }

    pub fn in_flight(&self) -> usize {
        self.slots.in_use()
    }
}
