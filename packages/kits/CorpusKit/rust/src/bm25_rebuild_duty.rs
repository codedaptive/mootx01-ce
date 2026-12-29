mod rebuild_back_off;
mod rebuild_stream;
mod run_duty_loop;

use crate::carried_claim_window::CarriedClaimWindow;
use crate::content_engine_queue::join_unless_current;
use crate::engine::BM25RebuildScheduling;
use crate::InvertedIndexStore;
use queuekit::{QueueBackend, QueueClaimGate, QueueKit};
use rebuild_stream::send_if_needed;
use run_duty_loop::run_duty_loop;
use std::sync::{Arc, Mutex, PoisonError, atomic::{AtomicBool, Ordering}, mpsc::{sync_channel, SyncSender}};
use std::thread::{self, JoinHandle};

pub struct BM25RebuildDuty {
    store: Arc<InvertedIndexStore>,
    stopped: Arc<AtomicBool>,
    requests: Mutex<Option<SyncSender<()>>>,
    threads: Mutex<Vec<JoinHandle<()>>>,
}

impl BM25RebuildDuty {
    pub(crate) fn start<B: QueueBackend + 'static>(
        queue: Arc<QueueKit<B>>,
        gate: Option<Arc<dyn QueueClaimGate>>,
        store: Arc<InvertedIndexStore>,
    ) -> Arc<Self> {
        let (requests, pending) = sync_channel(1);
        let sender_queue = queue.clone();
        let sender = thread::spawn(move || {
            while pending.recv().is_ok() {
                send_if_needed(&sender_queue);
            }
        });
        let stopped = Arc::new(AtomicBool::new(false));
        let duty = Arc::new(Self {
            store: store.clone(),
            stopped: stopped.clone(),
            requests: Mutex::new(Some(requests)),
            threads: Mutex::new(vec![sender]),
        });
        let scheduler: Arc<dyn BM25RebuildScheduling> = duty.clone();
        store.set_rebuild_scheduler(Arc::downgrade(&scheduler));
        // The claim window hook in force here, which only tests install, governs
        // this duty's worker for its life.
        let claim_window = CarriedClaimWindow::capture();
        let worker =
            thread::spawn(move || claim_window.run(|| run_duty_loop(queue, gate, store, stopped)));
        duty.threads.lock().unwrap_or_else(PoisonError::into_inner).push(worker);
        duty
    }

    pub fn stop(&self) {
        self.store.detach_rebuild_scheduler(self);
        self.stopped.store(true, Ordering::SeqCst);
        self.requests.lock().unwrap_or_else(PoisonError::into_inner).take();
        for thread in self.threads.lock().unwrap_or_else(PoisonError::into_inner).drain(..) {
            join_unless_current(thread);
        }
    }
}

impl BM25RebuildScheduling for BM25RebuildDuty {
    fn schedule_rebuild(&self) {
        if let Some(requests) = self.requests.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            let _ = requests.try_send(());
        }
    }
}

impl Drop for BM25RebuildDuty {
    fn drop(&mut self) {
        self.stop();
    }
}
