//! `TapRows`: the row store `TapStorage` vends, logging each call before it forwards.

use super::*;

/// A forwarding row store: logs each call, fires the armed hooks around it, and after a
/// plain call moves the backend's notifications through the held observer.
pub(super) struct TapRows {
    pub(super) inner: Arc<dyn RowStore>,
    pub(super) tap: Arc<Tap>,
    pub(super) scope: Scope,
    pub(super) gate: Arc<HeldObserver>,
}

impl TapRows {
    pub(super) fn around<R>(&self, op: Op, table: &str, call: impl FnOnce() -> StorageResult<R>) -> StorageResult<R> {
        self.tap.record(op, table);
        self.tap.fire(op, table, Moment::Before)?;
        let value = call()?;
        self.tap.fire(op, table, Moment::After)?;
        if self.scope == Scope::Plain {
            self.gate.pump();
        }
        Ok(value)
    }
}
