use super::*;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::{Receiver, Sender, channel};

struct CountingBackend {
    resident: Option<i64>,
    worker: Option<i64>,
    samples: Arc<AtomicUsize>,
    gate: Option<(Sender<()>, Receiver<()>)>,
}

impl ModelRuntimeBackend for CountingBackend {
    fn classify(&mut self, _: &ClassificationRequest, _: &AtomicBool)
        -> Result<RuntimeClassification, RuntimeFailure> {
        Err(RuntimeFailure::InferenceFailed)
    }

    fn generate(&mut self, _: &StructuredGenerationRequest, _: &AtomicBool)
        -> Result<RuntimeGeneration, RuntimeFailure> {
        Err(RuntimeFailure::InferenceFailed)
    }

    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        self.samples.fetch_add(1, Ordering::SeqCst);
        RuntimeMemorySample {
            resident_bytes: self.resident,
            worker_bytes: self.worker,
            sampled_at_millis: now_millis,
        }
    }

    fn unload(&mut self) {
        if let Some((entered, release)) = &self.gate {
            let _ = entered.send(());
            let _ = release.recv();
        }
    }
}

pub(super) struct NoFactory;

impl ModelRuntimeBackendFactory for NoFactory {
    fn load(&self, _: &ModelPackageDescriptor)
        -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnavailableBackend)
    }
}

pub(super) fn seed_loaded(manager: &ModelRuntimeManager, id: &str, resident: i64, worker: i64,
    samples: &Arc<AtomicUsize>) -> Arc<Mutex<Box<dyn ModelRuntimeBackend>>> {
    seed_backend(manager, id, CountingBackend {
        resident: Some(resident), worker: Some(worker), samples: Arc::clone(samples), gate: None,
    })
}

fn seed_backend(manager: &ModelRuntimeManager, id: &str, backend: CountingBackend)
    -> Arc<Mutex<Box<dyn ModelRuntimeBackend>>> {
    let backend = Arc::new(Mutex::new(Box::new(backend) as Box<dyn ModelRuntimeBackend>));
    {
        let mut inner = manager.inner.lock().unwrap();
        inner.loaded.insert(id.into(), Loaded {
            backend: Arc::clone(&backend), last_use: now_millis(),
        });
    }
    backend
}

pub(super) fn seed_registered(manager: &ModelRuntimeManager, id: &str, peak: i64) {
    let descriptor = ModelPackageDescriptor {
        package_id: id.into(), checkpoint_revision: "r1".into(), assets: Vec::new(),
        tokenizer_hash: String::new(), architecture: "test".into(), precision: "f16".into(),
        backend_abi: "test".into(), adapter_version: "1".into(),
        supported_task_kinds: Default::default(), languages: Default::default(),
        input_limit: 1, output_limit: 1, installed_bytes: 1, estimated_peak_bytes: peak,
    };
    manager.inner.lock().unwrap().registered.insert(id.into(), Registration { descriptor, paused: false });
}

pub(super) struct UnloadGate {
    entered: Receiver<()>,
    returned: Sender<()>,
    release: Sender<()>,
}

pub(super) fn seed_gated(manager: &ModelRuntimeManager, peak: i64, samples: &Arc<AtomicUsize>) -> UnloadGate {
    let (entered_tx, entered) = channel();
    let (release, release_rx) = channel();
    let returned = entered_tx.clone();
    seed_registered(manager, "a", peak);
    seed_backend(manager, "a", CountingBackend {
        resident: Some(5), worker: Some(7), samples: Arc::clone(samples),
        gate: Some((entered_tx, release_rx)),
    });
    UnloadGate { entered, returned, release }
}

pub(super) fn while_unloading<T: Send, P>(gate: UnloadGate, unload: impl FnOnce() -> T + Send,
    probe: impl FnOnce() -> P) -> (P, T) {
    let UnloadGate { entered, returned, release } = gate;
    std::thread::scope(|scope| {
        let call = scope.spawn(move || {
            let result = unload();
            let _ = returned.send(());
            result
        });
        entered.recv().unwrap();
        let during = probe();
        drop(release);
        (during, call.join().unwrap())
    })
}

pub(super) fn assert_counted_unobserved(status: &RuntimeStatus, samples: &AtomicUsize) {
    assert_eq!(status.physical_copies, 1);
    assert_eq!(status.loaded_packages, ["a"]);
    assert_eq!(status.unobserved_backends, 1);
    assert_eq!(status.observed_resident_bytes, None);
    assert_eq!(status.observed_worker_bytes, None);
    assert_eq!(samples.load(Ordering::SeqCst), 0);
}

pub(super) fn seed_busy_handoff(manager: &ModelRuntimeManager, samples: &Arc<AtomicUsize>)
    -> Arc<Mutex<Box<dyn ModelRuntimeBackend>>> {
    let backend = seed_loaded(manager, "busy-pkg", 5, 7, samples);
    {
        let mut inner = manager.inner.lock().unwrap();
        let request_id = Uuid::new_v4();
        inner.busy.insert("busy-pkg".into());
        inner.waiters.push(Waiter {
            package_id: "busy-pkg".into(), request_id,
            priority: RuntimePriority::Foreground, granted: true,
        });
        inner.active.insert(request_id, (
            "busy-pkg".into(), Uuid::new_v4(), Arc::new(AtomicBool::new(false)),
        ));
    }
    backend
}
