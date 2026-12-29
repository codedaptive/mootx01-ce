// set_on_encoded.rs: `Corpus::set_on_encoded`, installing the coordination callback.

use super::*;

impl Corpus {
    /// Set (or replace) the `on_encoded` coordination callback. The orchestrator
    /// (GeniusLocusKit) installs this to roll up the touched LocusKit rooms after
    /// a batch encodes and before any of its jobs are replied terminal. The callback
    /// receives the source IDs and the pass's encode-end instant in epoch
    /// milliseconds, read from the drain clock (`with_drain_clock`).
    pub fn set_on_encoded<F>(&self, callback: F)
    where
        F: Fn(&[String], i64) + Send + Sync + 'static,
    {
        if let Ok(mut guard) = self.on_encoded.lock() {
            *guard = Some(Box::new(callback));
        }
    }
}
