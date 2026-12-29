//! The Rust derived observer runs every stream on one process-wide driver thread.
//! Each pass ticks the streams in turn; a stream's tick takes its buffered table
//! changes in arrival order, then its drawer source events, then its due retries,
//! and runs one retraction scan per changed or due source. Each scan, every delete
//! it emits included, finishes before the driver takes the next item, so a table
//! write that arrives while a scan is in flight waits in the stream's input and is
//! delivered after the scan's deletes. Twin of Swift `DerivedObserverOrderTests`.

use std::{collections::BTreeMap, sync::{Arc, Mutex, mpsc::{channel, Receiver, RecvTimeoutError}}, time::Duration};
use convergence_kit::types::SyncResult;
use genius_locus_kit::{derivation_sync_storage::{DerivationSyncStorage, SourceAccess}, derivations::*};
use persistence_kit::{*, inmemory::InMemoryStorage};
use uuid::Uuid;

/// The bound on the test's own waits (the scan parking, each delivered change), so a missing
/// event fails by assertion instead of hanging. The gate's wait has its own bound, `GATE_LIMIT`.
const WAIT: Duration = Duration::from_secs(2);
/// The bound on the gate's wait for `release`, so the driver thread never hangs whatever the
/// test's drop order or exit path. One minute, the same as the Swift twin's test time limit: far above `WAIT`, so a
/// loaded machine cannot end the gate before the test releases it.
const GATE_LIMIT: Duration = Duration::from_secs(60);
const DRAWER_ID: &str = "8d4f6b5e-a072-4193-8ebd-3f4a5b6c7d8e";
const RETRACTED_PART_ID: &str = "9e5a7c6f-b183-42a4-9fce-4a5b6c7d8e9f";
const LATER_PART_ID: &str = "af6b8d7a-c294-43b5-a0df-5b6c7d8e9fa0";

fn text(v:&str)->TypedValue { TypedValue::Text(v.into()) }
fn part(id:&str,result:&str,index:i64)->BTreeMap<String,TypedValue> {
    BTreeMap::from([("id".into(),text(id)),("result_id".into(),text(result)),("artifact_id".into(),text("facts-v1")),
        ("part_index".into(),TypedValue::Int(index)),("digest".into(),text("digest")),("payload".into(),TypedValue::Blob(vec![1]))])
}
/// Source access whose first check signals `parked`, then waits at most `GATE_LIMIT` for
/// `release`. A release, or a dropped `Sender`, refuses the row, so the scan emits its delete.
/// Reaching the bound permits the row, so the scan emits no delete and the [Delete, Insert]
/// assertion fails: the bound ends a hang but cannot produce the passing order.
/// Every later check permits.
fn gated_access(parked:std::sync::mpsc::Sender<()>,release:Receiver<()>)->Arc<SourceAccess> {
    let checks=Mutex::new(0u32);
    let release=Mutex::new(release);
    Arc::new(move |_:&str,_:&StorageRow|->SyncResult<bool> {
        let first={ let mut n=checks.lock().unwrap(); *n+=1; *n==1 };
        if !first { return Ok(true) }
        parked.send(()).unwrap();
        match release.lock().unwrap().recv_timeout(GATE_LIMIT) {
            Err(RecvTimeoutError::Timeout) => Ok(true),
            Ok(()) | Err(RecvTimeoutError::Disconnected) => Ok(false),
        }
    })
}

#[test]
fn scan_retraction_precedes_a_write_during_the_scan() {
    let s:Arc<dyn Storage>=Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(),BackendConfiguration::InMemory)));
    s.open(&SchemaDeclaration::new("ObserverOrderSources",1,vec![TableDeclaration::new("drawers",
        vec![ColumnDeclaration::text("id"),ColumnDeclaration::text("content"),ColumnDeclaration::int("adjectiveBitmap")],
        vec!["id".into()])])).unwrap();
    s.open(&DerivationStore::schema_declaration()).unwrap();
    s.row_store().insert("drawers",BTreeMap::from([("id".into(),text(DRAWER_ID)),
        ("content".into(),text("source body")),("adjectiveBitmap".into(),TypedValue::Int(0))])).unwrap();
    let result=DerivationResult::new(WorkKey::new(SourceRevision::new("estate",DRAWER_ID,
        DerivationIdentity::content_digest("source body"),"kind:0"),"fact-extraction","recipe","catalog","1"),
        "device","package","provider","quality",DerivationOutcome::CompleteEmpty,
        DerivationCoverage::new(vec!["shape".into()],BTreeMap::new(),vec![],true,None),vec![],1).unwrap();
    DerivationStore::new(s.clone()).stage(&result).unwrap();
    s.row_store().insert("derivation_result_parts",part(RETRACTED_PART_ID,&result.result_id,0)).unwrap();

    let (parked_tx,parked)=channel();
    let (release,release_rx)=channel();
    let gate=DerivationSyncStorage::with_source_access(s.clone(),gated_access(parked_tx,release_rx));
    let rx=gate.observer().observe("derivation_result_parts",
        [StorageEvent::Insert,StorageEvent::Update,StorageEvent::Delete].into_iter().collect()).unwrap();
    // A local drawer edit starts the source's retraction scan, which parks in its access check.
    s.row_store().update("drawers",BTreeMap::from([("content".into(),text("edited body"))]),
        &StoragePredicate::Eq(Column::new("drawers","id"),text(DRAWER_ID))).unwrap();
    parked.recv_timeout(WAIT).expect("the scan reaches its access check");
    s.row_store().insert("derivation_result_parts",part(LATER_PART_ID,&result.result_id,1)).unwrap();
    release.send(()).unwrap();

    let observed:Vec<_>=(0..2).map(|_| rx.recv_timeout(WAIT).map(|c|(c.event,c.row_key)).ok()).collect();
    assert_eq!(observed,vec![
        Some((StorageEvent::Delete,Uuid::parse_str(RETRACTED_PART_ID).ok())),
        Some((StorageEvent::Insert,Uuid::parse_str(LATER_PART_ID).ok())),
    ]);
}
