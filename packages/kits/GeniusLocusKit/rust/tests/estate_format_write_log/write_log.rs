use std::sync::{Arc, Mutex};

/// The write attempts recorded by one `CountingStorage` tree, in call order.
/// Clones share one list, so the storage, its row stores and its transactions
/// all report into the same log.
#[derive(Clone, Default)]
pub struct WriteLog(Arc<Mutex<Vec<String>>>, Arc<Mutex<Vec<String>>>, Arc<Mutex<Option<String>>>);

impl WriteLog {
    pub fn fail_delete(&self, table: &str) {
        *self.2.lock().unwrap() = Some(table.to_owned());
    }

    pub(super) fn refuses_delete(&self, table: &str) -> bool {
        self.2.lock().unwrap().as_deref() == Some(table)
    }

    pub(super) fn record(&self, attempt: impl Into<String>) {
        self.0.lock().expect("write log lock").push(attempt.into());
    }

    pub(super) fn read(&self, table: &str) {
        self.1.lock().expect("read log lock").push(table.to_owned());
    }

    pub fn tables_read(&self) -> Vec<String> {
        self.1.lock().expect("read log lock").clone()
    }

    pub fn clear(&self) {
        self.0.lock().expect("write log lock").clear();
        self.1.lock().expect("read log lock").clear();
    }

    /// Every write attempt recorded so far, in call order.
    pub fn attempts(&self) -> Vec<String> {
        self.0.lock().expect("write log lock").clone()
    }
}
