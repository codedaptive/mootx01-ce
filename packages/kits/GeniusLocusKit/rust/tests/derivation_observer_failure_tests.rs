// codechi:test rit
//! Derivation-observer failure paths (K-357, contract glk-derivation-sync-errors).
//!
//! An outbound authorizer error is not a denial (ConvergenceKit
//! `OutboundDecision.withholdAfterError`, CONVERGENCEKIT_SPEC I-14a): a change
//! whose check errors is withheld and reported, never retracted. A failed
//! source-indexed retraction scan is reported and retried while its stream
//! lasts; a source still pending when the stream ends is reported once as
//! `RetractionAbandoned`, and one whose retry succeeded is not. An inbound
//! delete through the wrapper fails when its check errors. Every failure
//! reaches the reporter installed with `with_failure_reporter`.

use std::{collections::{BTreeMap, BTreeSet}, sync::{Arc, Mutex, atomic::{AtomicU8, Ordering}, mpsc::Receiver}, time::{Duration, Instant}};
use convergence_kit::types::{SyncError, SyncResult};
use genius_locus_kit::derivation_sync_storage::{DerivationSyncFailure, DerivationSyncStorage, SourceAccess};
use persistence_kit::{*, inmemory::InMemoryStorage};
use uuid::Uuid;

/// How long a test waits for an observer event or a reported failure before it fails by assertion.
const WAIT: Duration = Duration::from_secs(2);
/// Values of the access switch: the check grants, denies, or errors.
const GRANT: u8 = 0;
const DENY: u8 = 1;
const FAULT: u8 = 2;

type Sink = Arc<Mutex<Vec<DerivationSyncFailure>>>;

fn storage() -> Arc<dyn Storage> {
    let s: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(),BackendConfiguration::InMemory)));
    let table = |name:&str,cols:Vec<ColumnDeclaration>,key:&str|TableDeclaration::new(name,cols,vec![key.into()]);
    s.open(&SchemaDeclaration::new("DerivationObserverFailures",1,vec![
        table("drawers",vec![ColumnDeclaration::text("id"),ColumnDeclaration::text("content"),ColumnDeclaration::int("adjectiveBitmap")],"id"),
        table("kg_facts",vec![ColumnDeclaration::text("id"),ColumnDeclaration::text("sourceDrawerID"),ColumnDeclaration::text("payload")],"id"),
    ])).unwrap();
    s
}
/// A source drawer at `tier` with a fresh lowercase id.
fn source(s:&dyn Storage,tier:i64)->String {
    let id=Uuid::new_v4().to_string();
    s.row_store().insert("drawers",fields(vec![("id",text(&id)),("content",text("Private source body")),("adjectiveBitmap",TypedValue::Int(tier<<6))])).unwrap();
    id
}
/// The access check: answers from the switch, and errors on FAULT (a transport failure, not a denial).
fn access(mode:Arc<AtomicU8>)->Arc<SourceAccess> {
    Arc::new(move |_:&str,_:&StorageRow|->SyncResult<bool> {
        match mode.load(Ordering::SeqCst) {
            GRANT => Ok(true),
            DENY => Ok(false),
            _ => Err(SyncError::TransportFailure { detail: "source access check unavailable".into() }),
        }
    })
}
/// The gate under test. Its access check reads `mode`; every failure it reports lands in the returned sink.
fn open_gate(base:Arc<dyn Storage>,mode:Arc<AtomicU8>)->(DerivationSyncStorage,Sink) {
    let sink:Sink=Arc::new(Mutex::new(Vec::new()));
    let reports=sink.clone();
    let gate=DerivationSyncStorage::with_source_access(base,access(mode))
        .with_failure_reporter(Arc::new(move |failure:&DerivationSyncFailure| reports.lock().unwrap().push(failure.clone())));
    (gate,sink)
}
/// Polls the reporter until a failure satisfies `found`. False when `WAIT` elapses first.
fn reported(sink:&Sink,found:impl Fn(&DerivationSyncFailure)->bool)->bool {
    let deadline=Instant::now()+WAIT;
    loop {
        if sink.lock().unwrap().iter().any(&found) { return true; }
        if Instant::now()>=deadline { return false; }
        std::thread::sleep(Duration::from_millis(5));
    }
}
/// Waits until this stream's entry has finished and dropped its reporter, so no more reports can arrive.
fn wait_for_entry_finish(sink: &Sink) {
    let deadline = Instant::now() + WAIT;
    while Arc::strong_count(sink) != 1 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(Arc::strong_count(sink), 1, "the stream entry must finish and drop its reporter within {WAIT:?}");
}
/// The abandoned retractions reported so far, as (table, source id, attempts), in report order.
fn abandonments(sink:&Sink)->Vec<(String,String,u32)> {
    sink.lock().unwrap().iter().filter_map(|failure|match failure {
        DerivationSyncFailure::RetractionAbandoned{table,source_id,attempts}=>Some((table.clone(),source_id.clone(),*attempts)),
        _=>None,
    }).collect()
}
/// Receives observer changes until one satisfies `found`. None when `WAIT` elapses first.
fn next_change(rx:&Receiver<TableChange>,found:impl Fn(&TableChange)->bool)->Option<TableChange> {
    let deadline=Instant::now()+WAIT;
    loop {
        let left=deadline.checked_duration_since(Instant::now())?;
        match rx.recv_timeout(left) {
            Ok(change) if found(&change) => return Some(change),
            Ok(_) => {}
            Err(_) => return None,
        }
    }
}
fn all_events()->BTreeSet<StorageEvent> {
    [StorageEvent::Insert,StorageEvent::Update,StorageEvent::Delete].into_iter().collect()
}
fn eq(table:&str,column:&str,value:&str)->StoragePredicate {
    StoragePredicate::Eq(Column::new(table,column),TypedValue::Text(value.into()))
}
fn fields(pairs:Vec<(&str,TypedValue)>)->BTreeMap<String,TypedValue>{pairs.into_iter().map(|(k,v)|(k.into(),v)).collect()}
fn text(value:&str)->TypedValue{TypedValue::Text(value.into())}

#[test]
fn observed_delete_is_body_free() {
    let s=storage();let mode=Arc::new(AtomicU8::new(GRANT));
    let (gate,_sink)=open_gate(s.clone(),mode);
    let source_id=source(s.as_ref(),0);
    let fact=Uuid::new_v4();let fact_id=fact.to_string();
    gate.row_store().insert("kg_facts",fields(vec![("id",text(&fact_id)),("sourceDrawerID",text(&source_id)),("payload",text("deleted body"))])).unwrap();
    let rx=gate.observer().observe("kg_facts",all_events()).unwrap();

    let deleted=s.row_store().delete("kg_facts",&eq("kg_facts","id",&fact_id)).unwrap();
    assert_eq!(deleted,1);
    let change=rx.recv_timeout(WAIT).expect("the deleted fact must be observed");
    assert_eq!(change.table,"kg_facts");
    assert_eq!(change.event,StorageEvent::Delete);
    assert_eq!(change.row_key,Some(fact));
    assert_eq!(change.values,None,"observed deletes must not retain the deleted row body");
    assert_eq!(change.changed_columns,None);
}

#[test]
fn authorizer_error_on_update_is_withheld_and_reported() {
    let s=storage();let mode=Arc::new(AtomicU8::new(GRANT));
    let (gate,sink)=open_gate(s.clone(),mode.clone());
    let source_id=source(s.as_ref(),0);
    let fact=Uuid::new_v4();let fact_id=fact.to_string();
    gate.row_store().insert("kg_facts",fields(vec![("id",text(&fact_id)),("sourceDrawerID",text(&source_id)),("payload",text("v0"))])).unwrap();
    let rx=gate.observer().observe("kg_facts",all_events()).unwrap();
    // The check errors: the update is withheld (no event) and reported.
    mode.store(FAULT,Ordering::SeqCst);
    gate.row_store().update("kg_facts",fields(vec![("payload",text("v1"))]),&eq("kg_facts","id",&fact_id)).unwrap();
    let was_reported=reported(&sink,|f|matches!(f,DerivationSyncFailure::AuthorizerError{..}));
    assert!(was_reported,"a failed authorizer check must be reported as AuthorizerError; the observer delivered {:?} instead",rx.try_recv());
    // The check clears: only the permitted v2 update may reach the observer.
    mode.store(GRANT,Ordering::SeqCst);
    gate.row_store().update("kg_facts",fields(vec![("payload",text("v2"))]),&eq("kg_facts","id",&fact_id)).unwrap();
    let next=rx.recv_timeout(WAIT);
    let observed=match &next { Ok(change)=>Some((change.event,change.row_key)), Err(_)=>None };
    assert_eq!(observed,Some((StorageEvent::Update,Some(fact))),"the next observed event must be the permitted update for the fact; got {:?}",next);
    let payload=next.as_ref().ok().and_then(|change|change.values.as_ref()).and_then(|values|values.get("payload"));
    assert_eq!(payload,Some(&text("v2")),"the first observed update must be permitted v2, not withheld v1");
    let failures=sink.lock().unwrap().to_vec();
    assert_eq!(failures.len(),1,"exactly one failure is reported in total; got {:?}",failures);
    let reports:Vec<(String,Option<Uuid>,StorageEvent)>=failures.iter().filter_map(|failure|match failure {
        DerivationSyncFailure::AuthorizerError{table,row_key,event,..}=>Some((table.clone(),*row_key,*event)),
        _=>None,
    }).collect();
    assert_eq!(reports,vec![("kg_facts".to_string(),Some(fact),StorageEvent::Update)],"exactly one AuthorizerError, for the withheld kg_facts update");
}

#[test]
fn failed_retraction_lookup_is_reported_and_retried() {
    let s=storage();let mode=Arc::new(AtomicU8::new(GRANT));
    let (gate,sink)=open_gate(s.clone(),mode.clone());
    // Tier 16 passes the tier gate, so the access check is consulted (tier 32 denies before it).
    let source_id=source(s.as_ref(),16);
    let fact=Uuid::new_v4();
    gate.row_store().insert("kg_facts",fields(vec![("id",text(&fact.to_string())),("sourceDrawerID",text(&source_id)),("payload",text("v0"))])).unwrap();
    let rx=gate.observer().observe("kg_facts",all_events()).unwrap();
    // The source changes while the check errors: the retraction scan fails and must be reported.
    mode.store(FAULT,Ordering::SeqCst);
    gate.row_store().update("drawers",fields(vec![("content",text("Revised source body"))]),&eq("drawers","id",&source_id)).unwrap();
    let lookup_failed=reported(&sink,|f|matches!(f,
        DerivationSyncFailure::RetractionLookupFailed{table,source_id:id,attempt:1,..} if table.as_str()=="kg_facts" && *id==source_id));
    assert!(lookup_failed,"a failed retraction scan must be reported as RetractionLookupFailed(kg_facts, the source, attempt 1); reports were {:?}",sink.lock().unwrap().to_vec());
    // The check now denies: the pending source is retried, and the retry retracts the fact.
    mode.store(DENY,Ordering::SeqCst);
    let retracted=next_change(&rx,|change|change.event==StorageEvent::Delete && change.row_key==Some(fact));
    assert!(retracted.is_some(),"the pending source must be retried and retract the fact (a delete for its row key) within the 2 s bound");
    // The retry succeeded, so the source is no longer pending when the stream ends.
    drop(rx); drop(gate);
    wait_for_entry_finish(&sink);
    assert!(abandonments(&sink).is_empty(),"a source whose retry retracted must not be reported abandoned; reports were {:?}",sink.lock().unwrap().to_vec());
}

#[test]
fn pending_retraction_is_reported_as_abandoned_when_the_stream_ends() {
    let s=storage();let mode=Arc::new(AtomicU8::new(GRANT));
    let (gate,sink)=open_gate(s.clone(),mode.clone());
    // Tier 16 passes the tier gate, so the access check is consulted.
    let source_id=source(s.as_ref(),16);
    gate.row_store().insert("kg_facts",fields(vec![("id",text(&Uuid::new_v4().to_string())),("sourceDrawerID",text(&source_id)),("payload",text("v0"))])).unwrap();
    let rx=gate.observer().observe("kg_facts",all_events()).unwrap();
    // The scan fails, so the source is pending.
    mode.store(FAULT,Ordering::SeqCst);
    gate.row_store().update("drawers",fields(vec![("content",text("Revised source body"))]),&eq("drawers","id",&source_id)).unwrap();
    let lookup_failed=reported(&sink,|f|matches!(f,
        DerivationSyncFailure::RetractionLookupFailed{table,source_id:id,attempt:1,..} if table.as_str()=="kg_facts" && *id==source_id));
    assert!(lookup_failed,"a failed retraction scan must be reported as RetractionLookupFailed(kg_facts, the source, attempt 1); reports were {:?}",sink.lock().unwrap().to_vec());
    // Dropping the wrapper ends this stream's entry, which reports its pending source before dropping the reporter.
    drop(rx); drop(gate);
    let was_abandoned=reported(&sink,|f|matches!(f,DerivationSyncFailure::RetractionAbandoned{..}));
    assert!(was_abandoned,"a source still pending when the stream ends must be reported as RetractionAbandoned; reports were {:?}",sink.lock().unwrap().to_vec());
    // The final count is meaningful only after the entry has dropped its reporter.
    wait_for_entry_finish(&sink);
    let abandoned=abandonments(&sink);
    assert_eq!(abandoned.len(),1,"the pending source is reported once; got {:?}",abandoned);
    let (table,id,attempts)=&abandoned[0];
    assert_eq!((table.as_str(),id.as_str()),("kg_facts",source_id.as_str()),"the report names kg_facts and the pending source");
    assert!(*attempts>=1,"attempts counts the failed scans; got {attempts}");
}

#[test]
fn uppercase_source_id_retracts() {
    let s=storage();let mode=Arc::new(AtomicU8::new(GRANT));
    let (gate,sink)=open_gate(s.clone(),mode.clone());
    // The drawer's id and the fact's sourceDrawerID are the same UPPERCASE text.
    let source_id=Uuid::new_v4().to_string().to_uppercase();
    gate.row_store().insert("drawers",fields(vec![("id",text(&source_id)),("content",text("Private source body")),("adjectiveBitmap",TypedValue::Int(0))])).unwrap();
    let fact=Uuid::new_v4();
    gate.row_store().insert("kg_facts",fields(vec![("id",text(&fact.to_string())),("sourceDrawerID",text(&source_id)),("payload",text("v0"))])).unwrap();
    let rx=gate.observer().observe("kg_facts",all_events()).unwrap();
    mode.store(DENY,Ordering::SeqCst);
    gate.row_store().update("drawers",fields(vec![("content",text("Revised source body"))]),&eq("drawers","id",&source_id)).unwrap();
    let retracted=next_change(&rx,|change|change.event==StorageEvent::Delete && change.row_key==Some(fact));
    assert!(retracted.is_some(),"an UPPERCASE source id must retract its fact (a delete for its row key) within the 2 s bound");
    assert!(sink.lock().unwrap().is_empty(),"a denial is not a failure; reports were {:?}",sink.lock().unwrap().to_vec());
}

#[test]
fn authorizer_error_on_inbound_delete_fails() {
    let s=storage();let mode=Arc::new(AtomicU8::new(GRANT));
    let (gate,_sink)=open_gate(s.clone(),mode.clone());
    let source_id=source(s.as_ref(),0);
    let fact=Uuid::new_v4().to_string();
    gate.row_store().insert("kg_facts",fields(vec![("id",text(&fact)),("sourceDrawerID",text(&source_id)),("payload",text("v0"))])).unwrap();
    mode.store(FAULT,Ordering::SeqCst);
    let predicate=eq("kg_facts","id",&fact);
    let outcome=gate.row_store().delete_sync("kg_facts",&predicate);
    assert!(outcome.is_err(),"an inbound delete whose authorizer check errors must fail, not succeed silently; got {:?}",outcome);
    let remaining=s.row_store().query("kg_facts",Some(&predicate),&[],None,None).unwrap();
    assert_eq!(remaining.len(),1,"the fact must still exist after the failed inbound delete");
}
