use std::sync::mpsc::{channel, Receiver, Sender};

use crate::fall_back_woken::Woken;

/// The fall-back mark and the lookups waiting for it, kept under the set's
/// state lock.
#[derive(Default)]
pub struct FallBackWatch {
    moving: bool,
    waiters: Vec<Sender<Woken>>,
}

impl FallBackWatch {
    /// A fall-back starts moving the set.
    pub fn begin(&mut self) {
        self.moving = true;
    }

    /// Whether a fall-back is moving the set.
    pub fn moving(&self) -> bool {
        self.moving
    }

    pub fn watch(&mut self) -> Receiver<Woken> {
        let (sender, receiver) = channel();
        self.waiters.push(sender);
        receiver
    }

    /// The fall-back ended: every waiting lookup is woken.
    pub fn end(&mut self) {
        self.moving = false;
        for waiter in self.waiters.drain(..) {
            let _ = waiter.send(Woken::Moved);
        }
    }
}

#[cfg(test)]
#[path = "fall_back_watch_tests.rs"]
mod tests;
