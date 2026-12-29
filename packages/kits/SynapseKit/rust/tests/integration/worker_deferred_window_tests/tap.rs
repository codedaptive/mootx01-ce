//! The row log (`Tap`) and the logging row store `TapRows` that writes it.

use super::*;

// MARK: - Row tap

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    Plain,
    Transaction,
}

/// The log and the armed worker hook, shared by every `TapRows` of one `TapStorage`.
/// Each log entry records whether that row call ran on the commit worker.
#[derive(Default)]
pub(super) struct Tap {
    log: Mutex<Vec<bool>>,
    pub(super) worker_after_commit: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl Tap {
    /// Arms a one-shot hook after the worker's next committed transaction.
    pub(super) fn arm_worker_after_commit(&self, action: Box<dyn FnOnce() + Send>) {
        *self.worker_after_commit.lock().expect("hook lock") = Some(action);
    }

    fn record(&self) {
        self.log.lock().expect("log lock").push(on_worker());
    }

    pub(super) fn len(&self) -> usize {
        self.log.lock().expect("log lock").len()
    }

    /// Row calls in log positions `from..to` made by the commit worker.
    pub(super) fn worker_io_between(&self, from: usize, to: usize) -> usize {
        self.log.lock().expect("log lock")[from..to].iter().filter(|worker| **worker).count()
    }
}

/// A forwarding row store: logs each call, and after a plain call moves the backend's
/// notifications through the held observer.
pub(super) struct TapRows {
    pub(super) inner: Arc<dyn RowStore>,
    pub(super) tap: Arc<Tap>,
    pub(super) scope: Scope,
    pub(super) gate: Arc<HeldObserver>,
}

impl TapRows {
    pub(super) fn around<R>(&self, call: impl FnOnce() -> StorageResult<R>) -> StorageResult<R> {
        self.tap.record();
        let value = call()?;
        if self.scope == Scope::Plain {
            self.gate.pump();
        }
        Ok(value)
    }
}
