use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

#[derive(Debug)]
struct SlotQueue {
    in_use: usize,
    next_ticket: u64,
    granted_through: u64,
}

#[derive(Debug)]
pub(crate) struct FifoSlots {
    capacity: usize,
    queue: Mutex<SlotQueue>,
    handed_over: Condvar,
}

impl FifoSlots {
    pub(crate) fn new(capacity: usize) -> FifoSlots {
        FifoSlots {
            capacity,
            queue: Mutex::new(SlotQueue { in_use: 0, next_ticket: 0, granted_through: 0 }),
            handed_over: Condvar::new(),
        }
    }

    pub(crate) fn acquire(&self) {
        let mut queue = self.lock();
        if queue.next_ticket == queue.granted_through && queue.in_use < self.capacity {
            queue.in_use += 1;
            return;
        }
        let ticket = queue.next_ticket;
        queue.next_ticket += 1;
        while queue.granted_through <= ticket {
            queue = self.handed_over.wait(queue).unwrap_or_else(PoisonError::into_inner);
        }
    }

    pub(crate) fn release(&self) {
        let mut queue = self.lock();
        if queue.next_ticket > queue.granted_through {
            queue.granted_through += 1;
            self.handed_over.notify_all();
        } else {
            queue.in_use = queue.in_use.saturating_sub(1);
        }
    }

    pub(crate) fn in_use(&self) -> usize {
        self.lock().in_use
    }

    #[cfg(test)]
    pub(crate) fn waiter_count(&self) -> usize {
        let queue = self.lock();
        (queue.next_ticket - queue.granted_through) as usize
    }

    fn lock(&self) -> MutexGuard<'_, SlotQueue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
