use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use corpus_kit::corpus::EmbeddingModelConfig;
use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use genius_locus_kit::brain::duty_census::DutyDebtStatus;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{
    DrainStatus, EstateCoordinator, EstateHandle, EstateKind, EstateLifetime, EstateProvisionParams, ModelDirectoryResolving, SyncMode,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

use crate::encoder_lane_off_support::{requested_since, RecordedRowStubEncoder, SpyResolver, NOW};

struct SwitchableResolver(Arc<Mutex<Option<PathBuf>>>);

impl ModelDirectoryResolving for SwitchableResolver {
    fn model_dir_for(&self, _model_id: &str) -> Option<PathBuf> {
        self.0.lock().unwrap().clone()
    }
}

fn frame(text: &str) -> CaptureFrame {
    CaptureFrame::new(text, CaptureChannel::Typed, "duty-lane-off", LatticeAnchor::udc("000"), "duty-lane-off", "test-v1")
}

fn provision(coord: &mut EstateCoordinator) -> EstateHandle {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let drawer_store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage: Arc<dyn Storage> = storage;
    coord.provision(new_database, drawer_store, storage, None, OwnerCredentials::new("duty-lane-off"),
            EstateProvisionParams {
                estate_name: "DutyLaneOffEstate".to_string(), kind: EstateKind::Glk,
                zoom_window_low: 1, zoom_window_high: 10, framework_profile: "KnowledgeWork".to_string(),
                sync_mode: SyncMode::None, lifetime: EstateLifetime::Durable,
            },
            vec![EmbeddingModelConfig::Deterministic])
        .expect("provision")
}

fn open() -> (EstateCoordinator, EstateHandle, Arc<Mutex<Vec<String>>>) {
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let mut coord = EstateCoordinator::new();
    coord.set_model_directory_resolver(Box::new(SpyResolver(Arc::clone(&calls))));
    let handle = provision(&mut coord);
    (coord, handle, calls)
}

fn activate(coord: &mut EstateCoordinator, handle: &EstateHandle) {
    coord.install_span_encoder_maker(Some(Box::new(|_, _, _, _| {
        Ok(Arc::new(RecordedRowStubEncoder::new()) as Arc<dyn SpanEncoder>)
    })));
    coord.set_model_directory_resolver(Box::new(crate::fixed_directory_resolver::FixedDirectoryResolver(PathBuf::from("/model"))));
    assert!(coord.registered_span_encoder(handle).is_some(), "resolver installation turns the lane on");
    coord.activate_span_encoder_if_provisioned(handle, false).expect("activate");
}

#[test]
fn duty_lane_off_holds_its_debt_and_runs_nothing() {
    let (mut coord, handle, calls) = open();
    let requested_before = calls.lock().unwrap().len();
    coord.capture(&handle, frame("duty lane off first drawer"), NOW).expect("capture");

    let ticket = coord.foreground_gate().enter();
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::SpanEncode, NOW).expect("busy held debt"), 0);
    drop(ticket);
    let owed = coord.duty_debt_at(&handle, DutyKind::SpanEncode, NOW).expect("debt");
    coord.capture(&handle, frame("duty lane off second drawer"), NOW + 1_000).expect("capture");
    let held = coord.duty_debt_at(&handle, DutyKind::SpanEncode, NOW + 2_000).expect("held debt");
    assert!(owed > 0 && held == owed, "the first debt remains held after a write");
    for offset in [0, 30_000, 60_000, 90_000] {
        let enqueued = coord.enqueue_duty(&handle, DutyKind::SpanEncode, NOW + offset).expect("enqueue");
        coord.enqueue_owed_duties(&handle, NOW + offset).expect("enqueue owed");
        let drain = coord.drain_duty(&handle, DutyKind::SpanEncode, NOW + offset).expect("drain");
        let rows = [
            ("enqueue sends nothing", !enqueued),
            ("the drain runs nothing", (drain.jobs_run, drain.units_paid, drain.remaining_debt, drain.lease_held) == (0, 0, owed, false)),
            ("no activation attempt after open", requested_since(&calls, requested_before).is_empty()),
        ];
        for (row, holds) in rows {
            assert!(holds, "{row} at {offset}ms");
        }
    }
    assert_eq!(coord.encoder_lane_off_lines(), 1, "one lane-off line across the ticks of one open");
    activate(&mut coord, &handle);
    assert!(coord.registered_span_encoder(&handle).is_some(), "the public entry turns the lane on");
    assert_eq!(coord.encoder_lane_off_lines(), 1, "the resolver install adds no lane-off line");
    let fresh = coord.duty_debt_at(&handle, DutyKind::SpanEncode, NOW + 120_000).expect("fresh debt");
    assert!(fresh > owed, "the next count is fresh and sees the second drawer: {fresh} after {owed}");
    assert!(coord.enqueue_duty(&handle, DutyKind::SpanEncode, NOW + 120_000).expect("enqueue active"));
    let paid = coord.drain_duty(&handle, DutyKind::SpanEncode, NOW + 120_000).expect("drain active");
    assert!(paid.units_paid > 0 && paid.remaining_debt < fresh, "active drain pays debt: {paid:?}");
    coord.close(&handle).expect("close");
}

#[test]
fn duty_lane_off_debt_status_has_lane_off_reason() {
    for dead in [false, true] {
        let (coord, handle, _) = open();
        coord.capture(&handle, frame("duty lane off drawer"), NOW).expect("capture");
        if dead {
            coord.turn_span_encoder_lane_off_for_testing(&handle, &EncoderModelSpec::floor(), "dead");
        }
        let owed = coord.duty_debt_at(&handle, DutyKind::SpanEncode, NOW).expect("debt");
        assert!(owed > 0);
        assert_eq!(coord.duty_debt_status(&handle, DutyKind::SpanEncode, NOW).expect("status"),
            DutyDebtStatus { owed, payable: 0, stop_reason: Some("no encoder".to_string()) },
            "dead lane: {dead}");
    }
}

#[test]
fn duty_lane_off_resolver_install_retries_open_estates_but_not_dead_lanes() {
    let (mut coord, first, _) = open();
    let second = provision(&mut coord);
    let dead = provision(&mut coord);
    for handle in [&first, &second, &dead] {
        coord.capture(handle, frame("resolver retry drawer"), NOW).expect("capture");
        assert!(coord.registered_span_encoder(handle).is_none());
    }
    coord.turn_span_encoder_lane_off_for_testing(&dead, &EncoderModelSpec::floor(), "dead");
    coord.install_span_encoder_maker(Some(Box::new(|_, _, _, _| {
        Ok(Arc::new(RecordedRowStubEncoder::new()) as Arc<dyn SpanEncoder>)
    })));
    coord.set_model_directory_resolver(Box::new(crate::fixed_directory_resolver::FixedDirectoryResolver(PathBuf::from("/model"))));
    for (name, handle) in [("first", &first), ("second", &second)] {
        assert!(coord.registered_span_encoder(handle).is_some(), "{name} activates on resolver install");
        let status = coord.duty_debt_status(handle, DutyKind::SpanEncode, NOW).expect("status");
        assert!(status.owed > 0 && status.payable == status.owed && status.stop_reason.is_none(), "{name}: {status:?}");
    }
    let marker = coord.registered_span_encoder(&dead).expect("dead marker");
    assert!(matches!(marker.encode_query("probe"), Err(EncoderError::ModelDead(_))));
    let status = coord.duty_debt_status(&dead, DutyKind::SpanEncode, NOW).expect("dead status");
    assert!(status.owed > 0 && status.payable == 0);
    assert_eq!(status.stop_reason.as_deref(), Some("no encoder"));
}

#[test]
fn duty_lane_off_drain_status_holds_until_activation() {
    let (mut coord, handle, _) = open();
    coord.capture(&handle, frame("first drawer"), NOW).expect("capture");
    let first = coord.drain_statuses_at(&handle, NOW).expect("first status");
    coord.capture(&handle, frame("second drawer"), NOW + 1_000).expect("capture");
    let held = coord.drain_statuses_at(&handle, NOW + 2_000).expect("held status");
    for name in [DrainStatus::SPAN_ENCODE_NAME, DrainStatus::FACT_VECTORS_NAME] {
        let pending = |statuses: &[DrainStatus]| statuses.iter().find(|status| status.name == name).expect("lane").pending;
        assert_eq!(pending(&held), pending(&first), "{name} holds its first count while off");
    }
    activate(&mut coord, &handle);
    let active = coord.drain_statuses_at(&handle, NOW + 3_000).expect("active status");
    let span = |statuses: &[DrainStatus]| statuses.iter().find(|status| status.name == DrainStatus::SPAN_ENCODE_NAME).expect("span lane").pending;
    assert!(span(&first) > 0 && span(&active) > span(&first), "activation recounts the added drawer");
}

#[test]
fn duty_lane_off_maker_install_activates_an_open_estate() {
    let directory = Arc::new(Mutex::new(None));
    let mut coord = EstateCoordinator::new();
    coord.set_model_directory_resolver(Box::new(SwitchableResolver(Arc::clone(&directory))));
    let handle = provision(&mut coord);
    coord.capture(&handle, frame("maker install drawer"), NOW).expect("capture");
    assert!(coord.registered_span_encoder(&handle).is_none(), "lane off at open");
    *directory.lock().unwrap() = Some(PathBuf::from("/model"));
    coord.install_span_encoder_maker(Some(Box::new(|_, _, _, _| {
        Ok(Arc::new(RecordedRowStubEncoder::new()) as Arc<dyn SpanEncoder>)
    })));
    assert!(coord.registered_span_encoder(&handle).is_some(), "the maker install turns the lane on");
    assert_eq!(coord.encoder_lane_off_lines(), 1);
    let status = coord.duty_debt_status(&handle, DutyKind::SpanEncode, NOW).expect("status");
    assert_eq!(status.stop_reason, None, "{status:?}");
}
