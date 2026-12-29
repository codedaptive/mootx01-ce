// drawer_reads.rs: a test-only counter of reads of the `drawers` table,
// shared by the lib tests and the tests/ program.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// Reads of the `drawers` table while `on` is set: calls and rows returned.
#[derive(Default)]
pub struct DrawerReads { on: AtomicBool, calls: AtomicUsize, rows: AtomicUsize }
impl DrawerReads {
    pub(super) fn record(&self, table: &str, rows: usize) {
        if table == "drawers" && self.on.load(Ordering::SeqCst) {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.rows.fetch_add(rows, Ordering::SeqCst);
        }
    }
    pub fn measure(&self, work: impl FnOnce()) -> (usize, usize) {
        self.calls.store(0, Ordering::SeqCst); self.rows.store(0, Ordering::SeqCst);
        self.on.store(true, Ordering::SeqCst);
        work();
        self.on.store(false, Ordering::SeqCst);
        (self.calls.load(Ordering::SeqCst), self.rows.load(Ordering::SeqCst))
    }
}
