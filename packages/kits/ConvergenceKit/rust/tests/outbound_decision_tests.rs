// codechi:test rit
//! The observe-time verdict on a local change under an outbound authorizer:
//! a denial retracts an update (delete for every peer) or withholds an
//! insert; an authorizer ERROR withholds and is reported, never retracted.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use convergence_kit::outbound_authorization::{OutboundDecision, OutboundSyncAuthorizing};
use convergence_kit::{
    SyncError, SyncEventKind, SyncManifest, SyncRecord, SyncResult, SyncValueBox, SyncValueMap,
};
use crate::json_conformance_tests::{assert_refused_out_of_range, refusal_of};
use persistence_kit::observer::{ChangeOrigin, StorageEvent, TableChange};
use persistence_kit::TypedValue;
use substrate_types::hlc::HLC;
use uuid::Uuid;

struct Fixed(bool);
impl OutboundSyncAuthorizing for Fixed {
    fn permits_outbound(&self, _table: &str, _values: &BTreeMap<String, TypedValue>) -> SyncResult<bool> { Ok(self.0) }
}
struct Failing;
impl OutboundSyncAuthorizing for Failing {
    fn permits_outbound(&self, _table: &str, _values: &BTreeMap<String, TypedValue>) -> SyncResult<bool> {
        Err(SyncError::TransportFailure { detail: "boom".into() })
    }
}

fn manifest(authorizer: Option<Arc<dyn OutboundSyncAuthorizing>>) -> SyncManifest {
    let mut m = SyncManifest::new("test", 1, "test", vec![]);
    m.outbound_authorizer = authorizer;
    m
}

fn change(event: StorageEvent) -> TableChange {
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Text("r1".into()));
    TableChange { table: "items".into(), event, row_key: None, values: Some(values), hlc: None, origin: ChangeOrigin::Local, changed_columns: None }
}

#[test]
fn permitted_is_sent_as_it_is() {
    match manifest(Some(Arc::new(Fixed(true)))).outbound_decision(change(StorageEvent::Update)) {
        OutboundDecision::Send(sent) => {
            assert_eq!(sent.event, StorageEvent::Update);
            assert_eq!(sent.values.as_ref().and_then(|v| v.get("id")), Some(&TypedValue::Text("r1".into())));
        }
        other => panic!("expected send, got {other:?}"),
    }
}

#[test]
fn denied_update_is_retracted_and_denied_insert_is_withheld() {
    match manifest(Some(Arc::new(Fixed(false)))).outbound_decision(change(StorageEvent::Update)) {
        OutboundDecision::Send(retracted) => {
            assert_eq!(retracted.event, StorageEvent::Delete);
            assert!(retracted.values.is_none());
        }
        other => panic!("expected the retraction, got {other:?}"),
    }
    assert!(matches!(
        manifest(Some(Arc::new(Fixed(false)))).outbound_decision(change(StorageEvent::Insert)),
        OutboundDecision::Withhold
    ));
}

#[test]
fn authorizer_error_withholds_and_never_retracts() {
    for event in [StorageEvent::Update, StorageEvent::Insert] {
        match manifest(Some(Arc::new(Failing))).outbound_decision(change(event)) {
            OutboundDecision::WithholdAfterError(SyncError::TransportFailure { detail }) => assert_eq!(detail, "boom"),
            other => panic!("expected withhold after error for {event:?}, got {other:?}"),
        }
    }
}

#[test]
fn delete_passes_through_and_no_authorizer_sends_everything() {
    assert!(matches!(
        manifest(Some(Arc::new(Failing))).outbound_decision(change(StorageEvent::Delete)),
        OutboundDecision::Send(c) if c.event == StorageEvent::Delete
    ));
    assert!(matches!(manifest(None).outbound_decision(change(StorageEvent::Update)), OutboundDecision::Send(_)));
}

// ── Public entry: SyncManifest::authorize_outbound, timestamps ──
//
// A timestamp reaches the authoriser as the row holds it, in milliseconds. A boxed
// record whose seconds are out of range is refused before the authoriser is called,
// with a structured error. The refusal is not a denial, so the record is not
// retracted to a delete.

/// Records each values map it is asked to judge, and permits each one. An empty
/// `seen` after a call means the authoriser was never reached.
struct Recording {
    seen: Mutex<Vec<BTreeMap<String, TypedValue>>>,
}

impl OutboundSyncAuthorizing for Recording {
    fn permits_outbound(&self, _table: &str, values: &BTreeMap<String, TypedValue>) -> SyncResult<bool> {
        self.seen.lock().expect("recording lock").push(values.clone());
        Ok(true)
    }
}

fn insert_record(values: SyncValueMap) -> SyncRecord {
    let hlc = HLC { physical_time: 1, logical_count: 0, node_id: 1 };
    SyncRecord::new("items", SyncEventKind::Insert, Uuid::nil(), Some(values), hlc, 1, "test")
}

/// A valid timestamp: the authoriser judges the value in milliseconds, with the
/// instant truncated to whole seconds on the way out.
#[test]
fn timestamp_unit_authorize_outbound_shows_authoriser_milliseconds() {
    let recording = Arc::new(Recording { seen: Mutex::new(Vec::new()) });
    let m = manifest(Some(recording.clone()));
    let mut values = BTreeMap::new();
    values.insert("at".to_string(), TypedValue::Timestamp(1_700_000_000_123));
    let sent = m
        .authorize_outbound(insert_record(SyncValueMap::from_typed(values)))
        .expect("a valid timestamp must pass the authoriser");
    assert_eq!(sent.event, SyncEventKind::Insert, "a permitted record is sent as it is");
    let seen = recording.seen.lock().expect("recording lock");
    assert_eq!(seen.len(), 1, "the authoriser is asked once");
    assert_eq!(seen[0].get("at"), Some(&TypedValue::Timestamp(1_700_000_000_000)));
}

/// An out-of-range timestamp in the boxed record is refused by the public entry point
/// with a DecodingFailure, and the authoriser is never called. It is not denied.
#[test]
fn timestamp_unit_authorize_outbound_refuses_before_authoriser() {
    let boxed_values = [
        SyncValueBox::Timestamp(9_007_199_254_740_993),
        SyncValueBox::Timestamp(-9_007_199_254_740_993),
        SyncValueBox::Timestamp(i64::MAX),
        SyncValueBox::Timestamp(i64::MIN),
        SyncValueBox::Array(vec![SyncValueBox::Timestamp(-9_007_199_254_740_993)]),
        SyncValueBox::Array(vec![SyncValueBox::Array(vec![SyncValueBox::Timestamp(i64::MIN)])]),
    ];
    for boxed in boxed_values {
        let recording = Arc::new(Recording { seen: Mutex::new(Vec::new()) });
        let m = manifest(Some(recording.clone()));
        let mut entries = BTreeMap::new();
        entries.insert("at".to_string(), boxed);
        let err = refusal_of(m.authorize_outbound(insert_record(SyncValueMap { entries })));
        assert_refused_out_of_range(&err, "boxed outbound record");
        assert!(
            recording.seen.lock().expect("recording lock").is_empty(),
            "the authoriser must not be reached for an out-of-range boxed timestamp"
        );
    }
}
