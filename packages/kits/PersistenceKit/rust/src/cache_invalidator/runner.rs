//! `CacheInvalidatorRunner`: the backend-owned thread that evicts on each change.

use super::InvalidatorProbe;
use crate::caching_row_store::CachingRowStore;
use crate::observer::TableChange;
#[cfg(test)]
use std::sync::atomic::AtomicU64;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc::Receiver, Arc, Mutex};
use std::thread::JoinHandle;

/// Backend-owned runner. The receiver never owns the cache or its connection.
pub(crate) struct CacheInvalidatorRunner {
    stop: Arc<AtomicBool>,
    unsubscribe_all: Box<dyn Fn() + Send + Sync>,
    thread: Mutex<Option<JoinHandle<()>>>,
    #[cfg(test)]
    probe: InvalidatorProbe,
}

impl CacheInvalidatorRunner {
    pub(crate) fn start(
        cache: &Arc<CachingRowStore>,
        receiver: Receiver<TableChange>,
        unsubscribe_all: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let probe = InvalidatorProbe {
            cache: Arc::downgrade(cache),
            exited: Arc::new(AtomicBool::new(false)),
            #[cfg(test)]
            passes: Arc::new(AtomicU64::new(0)),
            #[cfg(test)]
            applied: Arc::new(Mutex::new(None)),
        };
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = stop.clone();
        let thread_probe = probe.clone();
        let thread = std::thread::spawn(move || {
            while !thread_stop.load(Ordering::Acquire) && thread_probe.cache.strong_count() != 0 {
                #[cfg(test)]
                thread_probe.passes.fetch_add(1, Ordering::AcqRel);
                // Stop drops our registry sender, waking this wait by disconnection.
                match receiver.recv() {
                    Ok(change) => {
                        let Some(cache) = thread_probe.cache.upgrade() else { break };
                        cache.invalidate(&change.table, change.row_key);
                        #[cfg(test)]
                        thread_probe.note_applied(&change);
                    }
                    Err(_) => break,
                }
            }
            thread_probe.exited.store(true, Ordering::Release);
        });
        Self {
            stop,
            unsubscribe_all: Box::new(unsubscribe_all),
            thread: Mutex::new(Some(thread)),
            #[cfg(test)]
            probe,
        }
    }

    pub(crate) fn stop(&self) {
        self.stop.store(true, Ordering::Release);
        (self.unsubscribe_all)();
        if let Some(thread) = self.thread.lock().unwrap().take() {
            let _ = thread.join();
        }
    }

    #[cfg(test)]
    pub(crate) fn probe(&self) -> InvalidatorProbe {
        self.probe.clone()
    }
}

impl Drop for CacheInvalidatorRunner {
    fn drop(&mut self) {
        self.stop();
    }
}
