//! The row log: each row call's op, table and thread, and the one-shot hooks a test arms.

use super::*;

// MARK: - Row tap

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Op {
    Insert,
    Upsert,
    Update,
    Delete,
    InsertSync,
    UpsertSync,
    DeleteSync,
    Query,
    QueryProjected,
    Count,
    CountGrouped,
    QueryProjectedSkipCorrupt,
    QuerySkipCorrupt,
    QueryAsOf,
    QueryProjectedAsOf,
    QuerySkipCorruptAsOf,
}

pub(super) const READS: &[Op] = &[
    Op::Query,
    Op::QueryProjected,
    Op::Count,
    Op::CountGrouped,
    Op::QueryProjectedSkipCorrupt,
    Op::QuerySkipCorrupt,
    Op::QueryAsOf,
    Op::QueryProjectedAsOf,
    Op::QuerySkipCorruptAsOf,
];
pub(super) const UPSERTS: &[Op] = &[Op::Upsert, Op::UpsertSync];

impl Op {
    fn is_write(self) -> bool {
        !READS.contains(&self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Moment {
    Before,
    After,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    Plain,
    Transaction,
}

/// One row call that reached the backend.
#[derive(Clone, Debug)]
pub(super) struct Io {
    pub(super) op: Op,
    pub(super) table: String,
    pub(super) thread: ThreadId,
}

pub(super) struct Hook {
    ops: &'static [Op],
    pub(super) table: String,
    moment: Moment,
    pub(super) action: Action,
}

/// The log and the armed hooks, shared by every `TapRows` of one `TapStorage`.
#[derive(Default)]
pub(super) struct Tap {
    pub(super) log: Mutex<Vec<Io>>,
    pub(super) hooks: Mutex<Vec<Hook>>,
    pub(super) before_commit: Mutex<Option<Action>>,
    pub(super) after_commit: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl Tap {
    /// Arms `action` to run once at the next matching row call on a non-worker thread.
    pub(super) fn arm(&self, ops: &'static [Op], table: &str, moment: Moment, action: Action) {
        self.hooks.lock().expect("hooks lock").push(Hook { ops, table: table.to_string(), moment, action });
    }

    /// Arms `action` to run once inside the next transaction, after its block returned and
    /// before the backend commits. An `Err` rolls the transaction back.
    pub(super) fn arm_before_commit(&self, action: Action) {
        *self.before_commit.lock().expect("hook lock") = Some(action);
    }

    /// Arms `action` to run once after the next transaction committed, before it returns.
    pub(super) fn arm_after_commit(&self, action: Box<dyn FnOnce() + Send>) {
        *self.after_commit.lock().expect("hook lock") = Some(action);
    }

    pub(super) fn record(&self, op: Op, table: &str) {
        self.log.lock().expect("log lock").push(Io {
            op,
            table: table.to_string(),
            thread: std::thread::current().id(),
        });
    }

    pub(super) fn fire(&self, op: Op, table: &str, moment: Moment) -> StorageResult<()> {
        if on_worker() {
            return Ok(());
        }
        let hook = {
            let mut hooks = self.hooks.lock().expect("hooks lock");
            let found = hooks
                .iter()
                .position(|hook| hook.moment == moment && hook.table == table && hook.ops.contains(&op));
            found.map(|index| hooks.remove(index))
        };
        hook.map_or(Ok(()), |hook| (hook.action)())
    }

    pub(super) fn len(&self) -> usize {
        self.log.lock().expect("log lock").len()
    }

    /// Row calls made on `thread` so far.
    pub(super) fn io_on(&self, thread: ThreadId) -> usize {
        self.log.lock().expect("log lock").iter().filter(|io| io.thread == thread).count()
    }

    /// Writes to `table` (exact name) so far.
    pub(super) fn writes_to(&self, table: &str) -> usize {
        self.log
            .lock()
            .expect("log lock")
            .iter()
            .filter(|io| io.op.is_write() && io.table == table)
            .count()
    }
}

pub(super) fn me() -> ThreadId {
    std::thread::current().id()
}
