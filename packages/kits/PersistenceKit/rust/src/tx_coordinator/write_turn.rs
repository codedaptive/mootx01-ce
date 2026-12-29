//! The foreign-write gate: `TxCoordinator::write_turn` and the release a `WriteTurn` makes on drop.

use super::{TurnKind, TxCoordinator, WriteTurn};
use std::time::{Duration, Instant};

impl Drop for WriteTurn<'_> {
    fn drop(&mut self) {
        if let TurnKind::InFlight { ticketed } = self.kind {
            let me = std::thread::current().id();
            let mut s = self.coord.lock();
            if let Some(n) = s.in_flight.get_mut(&me) {
                *n -= 1;
                if *n == 0 {
                    s.in_flight.remove(&me);
                }
            }
            if ticketed {
                s.serving += 1;
            }
            self.coord.changed.notify_all();
        }
    }
}

impl TxCoordinator {
    /// Wait until the current thread may write, and hold that permission for
    /// the returned turn's life. See the module comment for the rule.
    pub(crate) fn write_turn(&self) -> WriteTurn<'_> {
        let me = std::thread::current().id();
        let mut s = self.lock();
        if s.owner == Some(me) {
            return WriteTurn { coord: self, kind: TurnKind::Owner };
        }
        if let Some(n) = s.in_flight.get_mut(&me) {
            // A write reached from inside this thread's own write turn.
            *n += 1;
            return WriteTurn { coord: self, kind: TurnKind::InFlight { ticketed: false } };
        }
        if s.owner.is_none() && s.queue_empty() {
            s.in_flight.insert(me, 1);
            return WriteTurn { coord: self, kind: TurnKind::InFlight { ticketed: false } };
        }
        let ticket = s.next_ticket;
        s.next_ticket += 1;
        let (started, mut waited) = (Instant::now(), Duration::ZERO);
        while !(s.owner.is_none() && s.serving == ticket && !s.others_in_flight(me)) {
            s = self.wait(s, "write", started, &mut waited);
        }
        // Hold the queue head (serving == ticket) until the turn drops, so the
        // next queued writer or bracket cannot start before this write ran.
        s.in_flight.insert(me, 1);
        WriteTurn { coord: self, kind: TurnKind::InFlight { ticketed: true } }
    }
}
