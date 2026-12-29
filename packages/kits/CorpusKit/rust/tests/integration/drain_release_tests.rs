mod engine {
    use corpus_kit::{
        ContentIndexJob, CorpusContentChange, CorpusContentConfiguration,
        CorpusContentEngine, CorpusContentSource, CorpusContentStore, CorpusDocumentStore,
        CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
    };
    use persistence_kit::{inmemory::InMemoryStorage, Storage};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, Weak};
    use std::time::Duration;

    // Builds an in-memory engine and a source with one record.
    struct BusyFixture {
        engine: Arc<CorpusContentEngine>,
        source: Arc<CorpusDocumentStore>,
        record_id: String,
    }

    fn busy_fixture(id: &str, text: &str) -> BusyFixture {
        let storage: Arc<dyn Storage> =
            Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
        crate::schema_store::migrate_standalone_profile(storage.as_ref(), false);
        let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
        let record = source.put(text, id, 10).expect("put source");
        let engine = Arc::new(
            CorpusContentEngine::open(
                Arc::clone(&storage),
                CorpusContentConfiguration::new(
                    CorpusOperatingMode::Standalone,
                    CorpusIndexUnitPolicy::WholeContent,
                )
                .expect("configuration"),
                Arc::clone(&source) as Arc<dyn CorpusContentSource>,
                vec![EmbeddingModelConfig::Deterministic],
            )
            .expect("engine"),
        );
        BusyFixture {
            engine,
            source,
            record_id: record.id.clone(),
        }
    }

    /// The guard lives in the hook the engine owns, so it drops in the engine's
    /// field destruction on the worker, after `Drop` has taken the mounted
    /// state, and reads the queue at that release itself. Channels fix the
    /// order: the host releases its `Arc` only once the worker is parked in
    /// the hook (so the worker holds the last one), and the worker resumes
    /// only after that. The `recv_timeout` ceilings only turn a hang into a
    /// failure; they decide nothing about the observation.
    #[test]
    fn a_mid_pass_release_frees_the_queue_when_the_pass_ends() {
        use std::sync::mpsc;

        struct ObserveQueueOnDrop {
            queue: Weak<dyn std::any::Any + Send + Sync>,
            observed: mpsc::Sender<bool>,
        }
        impl Drop for ObserveQueueOnDrop {
            fn drop(&mut self) {
                let _ = self.observed.send(self.queue.upgrade().is_some());
            }
        }

        let BusyFixture { engine, source, record_id, .. } =
            busy_fixture("mid-pass-release", "one record for the parked pass");
        let record = source.record(&record_id).expect("record").expect("live record");
        engine.mount_ingest_queue().expect("mount queue");
        let weak_queue = engine.weak_ingest_queue().expect("mounted queue");
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        let (observed_tx, observed_rx) = mpsc::channel();
        let release_rx = Mutex::new(release_rx);
        let parked = AtomicBool::new(false);
        let guard = ObserveQueueOnDrop { queue: weak_queue, observed: observed_tx };
        engine.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
            let _ = &guard;
            if !parked.swap(true, Ordering::SeqCst) {
                let _ = entered_tx.send(());
                let _ = release_rx.lock().expect("release lock").recv();
            }
            Ok(())
        })));
        engine.enqueue_change(
            &ContentIndexJob::from_change(&CorpusContentChange::Upsert {
                id: record.id, revision: record.revision, digest: record.digest,
            }, None),
            10,
        ).expect("enqueue");
        // The timeout is only a hang guard; the channels determine the ordering.
        let ceiling = Duration::from_secs(30);
        entered_rx.recv_timeout(ceiling).expect("worker entered hook");
        assert_eq!(Arc::strong_count(&engine), 2, "host and parked worker own the engine");
        drop(engine);
        release_tx.send(()).expect("release worker");
        let queue_alive = observed_rx.recv_timeout(ceiling).expect("engine drop observed");
        assert!(!queue_alive, "queue still alive when the engine was released at the end of the parked pass");
    }
}

mod corpus {
    use corpus_kit::{Corpus, EmbeddingModelConfig};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Weak};
    use std::time::Duration;

    /// The guard lives in the hook the corpus owns, so it drops in the corpus's
    /// field destruction on the worker, after `Drop` has taken the mounted
    /// state, and reads the queue at that release itself. Channels fix the
    /// order: the host releases its `Arc` only once the worker is parked in
    /// the hook (so the worker holds the last one), and the worker resumes
    /// only after that. The `recv_timeout` ceilings only turn a hang into a
    /// failure; they decide nothing about the observation.
    #[test]
    fn a_mid_pass_release_frees_the_queue_when_the_pass_ends() {
        use persistence_kit::inmemory::InMemoryStorage;
        use std::sync::{mpsc, Mutex};

        struct ObserveQueueOnDrop {
            queue: Weak<dyn std::any::Any + Send + Sync>,
            observed: mpsc::Sender<bool>,
        }
        impl Drop for ObserveQueueOnDrop {
            fn drop(&mut self) {
                let _ = self.observed.send(self.queue.upgrade().is_some());
            }
        }

        let storage: Arc<dyn persistence_kit::Storage> =
            Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
        let corpus = Arc::new(
            Corpus::open(storage, EmbeddingModelConfig::Deterministic).expect("corpus"),
        );
        corpus.mount_ingest_queue().expect("mount queue");
        let weak_queue = corpus.weak_ingest_queue().expect("mounted queue");
        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        let (observed_tx, observed_rx) = mpsc::channel();
        let release_rx = Mutex::new(release_rx);
        let parked = AtomicBool::new(false);
        let guard = ObserveQueueOnDrop { queue: weak_queue, observed: observed_tx };
        corpus.arm_ingest_failure_hook(Some(Box::new(move |_id: &str| {
            let _ = &guard;
            if !parked.swap(true, Ordering::SeqCst) {
                let _ = entered_tx.send(());
                let _ = release_rx.lock().expect("release lock").recv();
            }
            Ok(())
        })));
        corpus.enqueue_ingest("one record for the parked pass", "mid-pass-release", 10)
            .expect("enqueue");
        // The timeout is only a hang guard; the channels determine the ordering.
        let ceiling = Duration::from_secs(30);
        entered_rx.recv_timeout(ceiling).expect("worker entered hook");
        drop(corpus);
        release_tx.send(()).expect("release worker");
        let queue_alive = observed_rx.recv_timeout(ceiling).expect("corpus drop observed");
        assert!(!queue_alive, "queue still alive when the corpus was released at the end of the parked pass");
    }
}
