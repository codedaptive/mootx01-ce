//! TxCoordinator construction, its lock and stall-reporting wait, and bracket ownership.

use super::{State, TxCoordinator, STALL_REPORT_INTERVAL};
use std::collections::HashMap;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

impl TxCoordinator {
    pub(crate) fn new() -> Self {
        TxCoordinator {
            state: Mutex::new(State {
                owner: None,
                depth: 0,
                next_ticket: 0,
                serving: 0,
                in_flight: HashMap::new(),
            }),
            changed: Condvar::new(),
        }
    }

    /// Test seam (`test-support` only outside unit tests): counts the unserved
    /// tickets of the one write queue: writes and transaction openers parked
    /// behind the holder, plus a queued write until its turn ends; a transaction
    /// bracket's owner is not counted.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn waiter_count(&self) -> usize {
        let s = self.lock();
        usize::try_from(s.next_ticket - s.serving).expect("gate waiter count exceeds usize")
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// Wait for a state change, reporting on stderr each time another
    /// `STALL_REPORT_INTERVAL` of wall time passes while still waiting.
    /// Wakeups that do not admit the waiter do not reset the clock. Never
    /// gives up. `waited` is the total time reported so far.
    pub(super) fn wait<'a>(&self, s: MutexGuard<'a, State>, what: &str, started: Instant, waited: &mut Duration) -> MutexGuard<'a, State> {
        let next_report = *waited + STALL_REPORT_INTERVAL;
        let remaining = next_report.saturating_sub(started.elapsed());
        let (s, _) = self.changed.wait_timeout(s, remaining).unwrap();
        if started.elapsed() >= next_report {
            *waited = next_report;
            eprintln!(
                "persistence-kit: a {what} on thread {:?} has waited {} s for an open transaction \
                 (owner {:?}, queue {}..{}); it is held until that transaction ends",
                std::thread::current().id(),
                waited.as_secs(),
                s.owner,
                s.serving,
                s.next_ticket,
            );
        }
        s
    }

    /// Claim the bracket for the current thread before touching the backend.
    /// Re-entrant for the owning thread. Otherwise waits its turn in the
    /// FIFO queue, until no bracket is open and no other thread's plain write
    /// is in flight. Must be followed by a matching `release_if_closed` once
    /// the caller knows the resulting depth, including on the failure path.
    pub(crate) fn acquire(&self) {
        let me = std::thread::current().id();
        let mut s = self.lock();
        if s.owner == Some(me) {
            return;
        }
        // A thread opening a bracket from inside its own write turn already
        // holds its place: it waits only for other threads' writes, never for
        // the queue behind its own turn. No writer does this today. If two
        // threads ever did it at once, each would wait for the other's turn
        // forever; a writer must not open a bracket while holding a turn
        // that another such writer could also be holding.
        let ticket = if s.in_flight.contains_key(&me) {
            None
        } else {
            let t = s.next_ticket;
            s.next_ticket += 1;
            Some(t)
        };
        let (started, mut waited) = (Instant::now(), Duration::ZERO);
        loop {
            let my_turn = ticket.map_or(true, |t| s.serving == t);
            if s.owner.is_none() && my_turn && !s.others_in_flight(me) {
                s.owner = Some(me);
                if ticket.is_some() {
                    s.serving += 1;
                }
                self.changed.notify_all();
                return;
            }
            s = self.wait(s, "transaction", started, &mut waited);
        }
    }

    /// Release ownership once the bracket depth has returned to zero (the
    /// whole bracket committed or rolled back, or a top-level begin failed
    /// before opening anything). No-op while the bracket is still open, and
    /// no-op unless the current thread is the owner: only the thread that
    /// holds a bracket can release it.
    pub(crate) fn release_if_closed(&self, depth: usize) {
        if depth == 0 {
            let mut s = self.lock();
            if s.owner == Some(std::thread::current().id()) {
                s.owner = None;
                self.changed.notify_all();
            }
        }
    }

    /// Open one bracket level, counting depth here (InMemory).
    pub(crate) fn enter(&self) {
        self.acquire();
        self.lock().depth += 1;
    }

    /// Close one bracket level opened by `enter`; releases ownership when the
    /// outermost level closes.
    pub(crate) fn exit(&self) {
        let mut s = self.lock();
        s.depth -= 1;
        if s.depth == 0 {
            s.owner = None;
            self.changed.notify_all();
        }
    }
}
