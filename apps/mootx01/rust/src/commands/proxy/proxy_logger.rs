use std::io::Write;
use std::sync::{Mutex, PoisonError};

use serving_lib::Logger;

pub(super) struct ProxyLogger<W: Write + Send> {
    out: Mutex<W>,
}

impl<W: Write + Send> ProxyLogger<W> {
    pub(super) fn new(out: W) -> Self {
        ProxyLogger { out: Mutex::new(out) }
    }
}

impl<W: Write + Send> Logger for ProxyLogger<W> {
    fn log(&self, line: &str) {
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = writeln!(out, "{line}");
    }
}
