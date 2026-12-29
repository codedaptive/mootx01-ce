//! The row log `Tap` and the logging row store `TapRows` that writes it.

use super::*;

// MARK: - Row tap

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    Plain,
    Transaction,
}

/// The log of row calls that reached the backend, one entry per call saying whether the
/// commit worker made it, shared by every `TapRows` of one `TapStorage`.
#[derive(Default)]
pub(crate) struct Tap {
    pub(in crate::support) log: Mutex<Vec<bool>>,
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
