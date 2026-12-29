//! Transaction bracket ownership and the foreign-write gate, shared by the
//! SQLite and InMemory backends.
//!
//! ## Bracket ownership
//!
//! A transaction bracket has an OWNING thread. Every entry point that can open
//! one on a storage (`Storage::transaction`, `DatasetStore::append_rows`, the
//! SQLite inventory snapshot) claims it with `acquire()` before touching the
//! backend. The SAME thread may re-enter (a `transaction()` block that opens
//! another `transaction()`, which nests as a SAVEPOINT). A DIFFERENT thread
//! blocks until the owner's bracket closes, so an unrelated caller's
//! independent transaction is never silently absorbed as a SAVEPOINT inside
//! another thread's bracket and discarded by its rollback.
//!
//! ## The foreign-write gate
//!
//! Ownership alone left plain writes ungated: a `row_store().insert` from
//! another thread while thread A's bracket was open ran on the same
//! connection (or the same InMemory state) and joined A's bracket. It was
//! rolled back with A, or committed early with it. Every row, audit and blob
//! write therefore takes a `WriteTurn` first:
//!
//! - the owner thread's writes proceed at once and run inside its bracket;
//! - with no bracket open and nobody queued, a write proceeds at once and is
//!   counted "in flight" until its turn drops, so no bracket can open between
//!   the writer's check and its write;
//! - otherwise the write takes a ticket and waits until no bracket is open
//!   and every earlier ticket has been served. Waiting is bounded only by
//!   the bracket's life: there is no timeout that would let the write in.
//!
//! Bracket openers take tickets from the same queue, so writers that waited
//! run after the commit or rollback in arrival order, ahead of any bracket
//! that arrived after them.
//!
//! A thread already inside a write turn (a write reached from inside another
//! write) re-enters without queuing; queuing there would wait on its own
//! turn. The turns are RAII guards, so a panicking writer still releases its
//! place.
//!
//! Panic-safety of brackets: `acquire`/`release_if_closed` are plain calls,
//! so a bracket that is still owned when its thread panics would hold every
//! other thread's write forever. `transaction()` therefore closes its level
//! with a drop guard on both backends (SQLite: roll back the level, then
//! release; InMemory: restore the snapshot, then `exit`). Every bracket is
//! such a block: there is no explicit begin/commit API whose bracket could
//! outlive a panicking caller (PERSISTENCEKIT_SPEC B-2a).

use std::collections::HashMap;
use std::sync::{Condvar, Mutex};
use std::thread::ThreadId;
use std::time::Duration;

mod brackets;
mod write_turn;

/// How long a waiter waits between stall reports. A wait has no timeout
/// (nothing is ever admitted early); past this interval each waiter writes
/// one diagnostic line per interval, so a block that waits on a foreign
/// writer, or two storages writing into each other's open brackets, shows up
/// as a named stall instead of a silent hang.
const STALL_REPORT_INTERVAL: Duration = Duration::from_secs(30);

struct State {
    /// Thread that owns the open bracket, if any.
    owner: Option<ThreadId>,
    /// Bracket depth for backends that count it here (InMemory, via
    /// `enter`/`exit`). SQLite counts depth in its connection's `Inner` and
    /// passes it to `release_if_closed`.
    depth: usize,
    /// Next ticket to hand out, and the ticket whose turn it is. The queue is
    /// empty when they are equal.
    next_ticket: u64,
    serving: u64,
    /// Plain-write turns currently held, per thread (re-entrant count).
    in_flight: HashMap<ThreadId, usize>,
}

impl State {
    fn queue_empty(&self) -> bool {
        self.serving == self.next_ticket
    }
    fn others_in_flight(&self, me: ThreadId) -> bool {
        self.in_flight.keys().any(|t| *t != me)
    }
}

pub(crate) struct TxCoordinator {
    state: Mutex<State>,
    changed: Condvar,
}

/// What a `WriteTurn` releases when it drops.
enum TurnKind {
    /// The owner thread writing inside its own bracket: nothing to release.
    Owner,
    /// A plain write counted in flight. `ticketed` writes also hold the queue
    /// head until they drop.
    InFlight { ticketed: bool },
}

/// Permission to perform one write. Hold it across the write; dropping it
/// releases the writer's place for brackets and queued writers.
pub(crate) struct WriteTurn<'a> {
    coord: &'a TxCoordinator,
    kind: TurnKind,
}

#[cfg(test)]
mod tests;
