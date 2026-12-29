// codechi:test rit
//! The cross encoder's lifecycle (CROSSENCODER_SPEC § 5.9): the lane state
//! the open reports (present, missing, mismatch), the state and retry
//! schedule after a failed load, and the idle release with its reload. The retry
//! and idle-release tests use an explicit clock (`now_millis`) and timings
//! passed through `set_cross_encoder_timings`; the constants are pinned against the shared vector
//! `SynapseKit/Tests/Fixtures/encoder/cross_encoder_lifecycle.json`. Twins of
//! Swift `CrossEncoderLifecycleTests`.

use genius_locus_kit::cross_encoder_lifecycle::{
    CrossEncoderTimings, CROSS_ENCODER_IDLE_UNLOAD_MILLIS, CROSS_ENCODER_RETRY_CAP_MILLIS,
    CROSS_ENCODER_RETRY_START_MILLIS,
};

/// The shared vector, read from SynapseKit's fixtures.
fn vector() -> serde_json::Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../SynapseKit/Tests/Fixtures/encoder/cross_encoder_lifecycle.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("lifecycle vector present")).expect("lifecycle vector parses")
}

/// The named constants are the vector's values (seconds there, milliseconds
/// here), and the doubling schedule they produce is the vector's schedule.
#[test]
fn timing_constants_and_retry_schedule_match_the_shared_vector() {
    let v = vector();
    let seconds = |key: &str| v[key].as_i64().unwrap();
    assert_eq!(CROSS_ENCODER_IDLE_UNLOAD_MILLIS, seconds("idle_unload_seconds") * 1000);
    assert_eq!(CROSS_ENCODER_RETRY_START_MILLIS, seconds("retry_start_seconds") * 1000);
    assert_eq!(CROSS_ENCODER_RETRY_CAP_MILLIS, seconds("retry_cap_seconds") * 1000);
    let defaults = CrossEncoderTimings::default();
    assert_eq!(defaults.idle_unload_millis, CROSS_ENCODER_IDLE_UNLOAD_MILLIS);
    for (index, wait) in v["retry_wait_seconds_by_consecutive_failure"].as_array().unwrap().iter().enumerate() {
        assert_eq!(defaults.retry_wait_millis(index as u32 + 1), wait.as_i64().unwrap() * 1000, "failure {}", index + 1);
    }
}

#[cfg(feature = "cross-encoder")]
mod lane {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Arc;

    use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, PairScorer, PlacementUnit};
    use genius_locus_kit::cross_encoder_lifecycle::{CrossEncoderLaneState, CrossEncoderTimings};
    use genius_locus_kit::cross_encoder_stage::reason;
    use genius_locus_kit::{
        BundledModelDirectoryResolver, EncoderLane, EncoderPlacementKind, EncoderPlacementReport, EncoderPlacementUnit,
        EstateCoordinator, EstateHandle, ModelDirectoryResolving,
    };
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::OwnerCredentials;

    use crate::fixed_directory_resolver::FixedDirectoryResolver;

    /// A pair scorer that is only loaded and reported, never asked to score.
    struct LoadedScorer(CrossEncoderProfile);
    impl PairScorer for LoadedScorer {
        fn profile(&self) -> &CrossEncoderProfile { &self.0 }
        fn backend(&self) -> &str { "test-double" }
        fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> { Ok(vec![0.0; spans.len()]) }
    }

    /// An estate whose provider is the encoder, opened through the activation
    /// the wire step runs.
    fn open_with(resolver: Option<Box<dyn ModelDirectoryResolving>>) -> (EstateCoordinator, EstateHandle) {
        let mut coordinator = EstateCoordinator::new();
        if let Some(resolver) = resolver {
            coordinator.set_model_directory_resolver(resolver);
        }
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(1_800_000_000, None).unwrap());
        let handle = coordinator.open(store, OwnerCredentials::new("cross-lifecycle"), 0, 100).unwrap();
        coordinator.provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID).unwrap();
        coordinator.apply_provisioned_embedding_provider(&handle);
        (coordinator, handle)
    }

    fn cross_report(coordinator: &EstateCoordinator, handle: &EstateHandle) -> EncoderPlacementReport {
        coordinator
            .encoder_placements(handle)
            .into_iter()
            .find(|report| report.kind == EncoderPlacementKind::Cross)
            .expect("a build with the cross encoder reports it")
    }

    fn not_loaded(why: Option<&str>) -> EncoderPlacementReport {
        EncoderPlacementReport {
            kind: EncoderPlacementKind::Cross,
            lane: EncoderLane::Recall,
            model_id: CrossEncoderProfile::minilm_l6().model_id,
            requested_unit: PlacementUnit::NeuralEngine,
            unit: EncoderPlacementUnit::NotLoaded,
            fallback_reason: why.map(str::to_owned),
            provider: None,
        }
    }

    /// A scratch data directory holding the four files of the packaged model
    /// at `models/<id>/`, with `vocab` as the vocabulary. The directory goes
    /// when the returned guard drops, pass or panic.
    fn scratch_model(tag: &str, vocab: &str) -> crate::scratch::ScratchDir {
        let root = crate::scratch::ScratchDir::new(&format!("cross-lifecycle-{tag}"));
        let dir = root.join("models").join(CrossEncoderProfile::minilm_l6().model_id);
        std::fs::create_dir_all(&dir).unwrap();
        for file in ["config.json", "tokenizer.json", "model.safetensors"] {
            std::fs::write(dir.join(file), b"{}").unwrap();
        }
        std::fs::write(dir.join("vocab.txt"), vocab).unwrap();
        root
    }

    /// Lane at open, model present: the check passed, the lane is on and idle
    /// (not-loaded, no reason) and nothing was loaded.
    #[test]
    fn open_with_the_model_present_is_lane_on_and_loads_nothing() {
        let (coordinator, handle) = open_with(Some(Box::new(FixedDirectoryResolver(std::env::temp_dir()))));
        assert_eq!(coordinator.cross_encoder_lane_state(&handle), Some(CrossEncoderLaneState::On));
        assert_eq!(cross_report(&coordinator, &handle), not_loaded(None));
        assert!(!coordinator.is_pair_scorer_registered(&handle));
    }

    /// Lane at open, model missing: lane off at open, `model_unavailable`.
    #[test]
    fn open_with_the_model_missing_is_lane_off() {
        let (coordinator, handle) = open_with(None);
        assert_eq!(coordinator.cross_encoder_lane_state(&handle), Some(CrossEncoderLaneState::Off));
        assert_eq!(cross_report(&coordinator, &handle), not_loaded(Some(reason::MODEL_UNAVAILABLE)));
        assert_eq!(coordinator.pair_scorer_for(&handle, 0, EncoderLane::Recall).err().as_deref(), Some(reason::MODEL_UNAVAILABLE));
    }

    /// Lane at open, files present but the vocabulary hash does not match the
    /// pinned one (the production resolver's integrity check): lane off.
    #[test]
    fn open_with_a_model_that_mismatches_its_hash_is_lane_off() {
        let root = scratch_model("mismatch", "not the pinned vocabulary");
        let (coordinator, handle) = open_with(Some(Box::new(BundledModelDirectoryResolver::new(root.to_path_buf()))));
        assert_eq!(coordinator.cross_encoder_lane_state(&handle), Some(CrossEncoderLaneState::Off));
        assert_eq!(cross_report(&coordinator, &handle), not_loaded(Some(reason::MODEL_UNAVAILABLE)));
    }

    /// After a failed load: temporarily unavailable (not off), reranking is
    /// skipped, and the wait before each retry follows the doubling schedule
    /// to the cap, read off the injected clock. A later success clears it.
    #[cfg(feature = "test-seams")]
    #[test]
    fn failed_load_follows_the_retry_schedule_and_a_later_success_clears_it() {
        let (coordinator, handle) = open_with(Some(Box::new(FixedDirectoryResolver(std::env::temp_dir()))));
        // 10 s start, 40 s cap: waits 10, 20, 40, 40.
        coordinator.set_cross_encoder_timings(CrossEncoderTimings {
            idle_unload_millis: 1_000_000, retry_start_millis: 10_000, retry_cap_millis: 40_000,
        });
        let attempts = Arc::new(AtomicU32::new(0));
        let healthy = Arc::new(AtomicBool::new(false));
        let (attempts_in, healthy_in) = (Arc::clone(&attempts), Arc::clone(&healthy));
        coordinator.install_pair_scorer_maker(Some(Box::new(move |profile, _, _| {
            attempts_in.fetch_add(1, Ordering::SeqCst);
            if healthy_in.load(Ordering::SeqCst) {
                Ok(Arc::new(LoadedScorer(profile.clone())))
            } else {
                Err(EncoderError::LoadFailed("out of memory".into()))
            }
        })));
        let unavailable = Some(reason::TEMPORARILY_UNAVAILABLE.to_string());
        // (clock, attempts after the call): a failure at 0 waits 10 s; the call at 9_999 is skipped;
        // 10_000 retries and waits 20 s; 29_999 skipped; 30_000 retries and waits 40 s;
        // 69_999 skipped; 70_000 retries and waits 40 s (capped, not 80 s); 109_999 skipped.
        for (clock, expected_attempts) in [
            (0, 1), (9_999, 1), (10_000, 2), (29_999, 2), (30_000, 3), (69_999, 3), (70_000, 4), (109_999, 4),
        ] {
            assert_eq!(coordinator.pair_scorer_for(&handle, clock, EncoderLane::Recall).err(), unavailable, "clock {clock}");
            assert_eq!(attempts.load(Ordering::SeqCst), expected_attempts, "attempts at clock {clock}");
            assert_eq!(coordinator.cross_encoder_lane_state(&handle), Some(CrossEncoderLaneState::TemporarilyUnavailable));
            assert_eq!(cross_report(&coordinator, &handle), not_loaded(Some(reason::TEMPORARILY_UNAVAILABLE)));
        }
        healthy.store(true, Ordering::SeqCst);
        let (_, cold) = coordinator.pair_scorer_for(&handle, 110_000, EncoderLane::Recall).expect("the retry loads");
        assert!(cold, "the retry that succeeds is a cold load");
        assert_eq!(coordinator.cross_encoder_lane_state(&handle), Some(CrossEncoderLaneState::On));
        assert_eq!(cross_report(&coordinator, &handle).unit, EncoderPlacementUnit::Cpu);
    }

    /// After the idle time with no rerank the scorer is released (lane still
    /// on, idle) and the next rerank loads it again; a scorer a host
    /// registered is never released.
    #[cfg(feature = "test-seams")]
    #[test]
    fn idle_release_then_reload_on_the_next_rerank() {
        let (coordinator, handle) = open_with(Some(Box::new(FixedDirectoryResolver(std::env::temp_dir()))));
        coordinator.set_cross_encoder_timings(CrossEncoderTimings {
            idle_unload_millis: 100_000, retry_start_millis: 10_000, retry_cap_millis: 40_000,
        });
        let loads = Arc::new(AtomicU32::new(0));
        let loads_in = Arc::clone(&loads);
        coordinator.install_pair_scorer_maker(Some(Box::new(move |profile, _, _| {
            loads_in.fetch_add(1, Ordering::SeqCst);
            Ok(Arc::new(LoadedScorer(profile.clone())))
        })));
        let (_, cold) = coordinator.pair_scorer_for(&handle, 0, EncoderLane::Recall).unwrap();
        assert!(cold);
        let (_, cold) = coordinator.pair_scorer_for(&handle, 50_000, EncoderLane::Recall).unwrap();
        assert!(!cold, "resident: no load");
        assert_eq!(cross_report(&coordinator, &handle).unit, EncoderPlacementUnit::Cpu);

        // Idle is counted from the last rerank (50_000): one millisecond short, nothing released.
        coordinator.release_idle_cross_encoders(149_999);
        assert!(coordinator.is_pair_scorer_registered(&handle));
        coordinator.release_idle_cross_encoders(150_000);
        assert!(!coordinator.is_pair_scorer_registered(&handle));
        assert_eq!(coordinator.cross_encoder_lane_state(&handle), Some(CrossEncoderLaneState::On));
        assert_eq!(cross_report(&coordinator, &handle), not_loaded(None));

        let (_, cold) = coordinator.pair_scorer_for(&handle, 150_001, EncoderLane::Recall).unwrap();
        assert!(cold, "the rerank after a release loads again");
        assert_eq!(loads.load(Ordering::SeqCst), 2);

        // A registered scorer has nothing to reload from and is never released.
        let (mut host, host_handle) = open_with(None);
        host.register_pair_scorer(&host_handle, Arc::new(LoadedScorer(CrossEncoderProfile::minilm_l6())));
        host.release_idle_cross_encoders(i64::MAX - 1);
        assert!(host.is_pair_scorer_registered(&host_handle));
    }
}
