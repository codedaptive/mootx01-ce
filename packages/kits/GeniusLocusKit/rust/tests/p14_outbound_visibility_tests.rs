// codechi:test rit
use std::{collections::BTreeMap, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Duration};
use convergence_kit::{SyncManifest, SyncRecord, SyncEventKind, record::SyncValueMap,
    outbound_authorization::OutboundSyncAuthorizing};
use genius_locus_kit::{derivation_sync_storage::DerivationSyncStorage, derivations::*};
use persistence_kit::{*, inmemory::InMemoryStorage};
use substrate_types::hlc::HLC;
use uuid::Uuid;

fn storage() -> Arc<dyn Storage> {
    let s: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(),BackendConfiguration::InMemory)));
    let table = |name:&str,cols:Vec<ColumnDeclaration>,key:&str|TableDeclaration::new(name,cols,vec![key.into()]);
    s.open(&SchemaDeclaration::new("P14VisibilitySources",1,vec![
        table("drawers",vec![ColumnDeclaration::text("id"),ColumnDeclaration::text("content"),ColumnDeclaration::int("adjectiveBitmap")],"id"),
        table("kg_facts",vec![ColumnDeclaration::text("id"),ColumnDeclaration::text("sourceDrawerID")],"id"),
        table("fact_derivation_bindings",vec![ColumnDeclaration::text("id"),ColumnDeclaration::text("result_id")],"id"),
        table("kg_fact_canonical_values",vec![ColumnDeclaration::text("fact_id"),ColumnDeclaration::blob("canonical_payload")],"fact_id"),
        table("derivation_work_claims",vec![ColumnDeclaration::text("id"),ColumnDeclaration::text("source_id")],"id"),
    ])).unwrap();
    s.open(&DerivationStore::schema_declaration()).unwrap(); s
}
fn source(s:&dyn Storage,tier:i64)->String {
    let id=Uuid::new_v4().to_string();
    s.row_store().insert("drawers",BTreeMap::from([("id".into(),TypedValue::Text(id.clone())),
        ("content".into(),TypedValue::Text("Private source body".into())),("adjectiveBitmap".into(),TypedValue::Int(tier<<6))])).unwrap(); id
}
fn result(id:&str)->DerivationResult {
    DerivationResult::new(WorkKey::new(SourceRevision::new("estate",id,
        DerivationIdentity::content_digest("Private source body"),"kind:0"),"fact-extraction","recipe","catalog","1"),
        "device","package","provider","quality",DerivationOutcome::CompleteEmpty,
        DerivationCoverage::new(vec!["shape".into()],BTreeMap::new(),vec![],true,None),vec![],1).unwrap()
}
fn stored(s:&dyn Storage,table:&str,id:&str)->BTreeMap<String,TypedValue> {
    s.row_store().query(table,Some(&eq(table,"id",id)),&[],Some(1),None).unwrap().remove(0).values
}
fn eq(table:&str,column:&str,value:&str)->StoragePredicate {
    StoragePredicate::Eq(Column::new(table,column),TypedValue::Text(value.into()))
}
fn fields(pairs:Vec<(&str,TypedValue)>)->BTreeMap<String,TypedValue>{pairs.into_iter().map(|(k,v)|(k.into(),v)).collect()}
fn text(v:&str)->TypedValue{TypedValue::Text(v.into())}
fn record(values:BTreeMap<String,TypedValue>,table:&str,id:&str)->SyncRecord {
    SyncRecord::new(table,SyncEventKind::Insert,Uuid::parse_str(id).unwrap(),Some(SyncValueMap::from_typed(values)),
        HLC::new(100,0,1),1,"test")
}
fn manifest(gate:Arc<DerivationSyncStorage>)->SyncManifest {
    let mut m=SyncManifest::new("test",1,"test",vec![]);m.outbound_authorizer=Some(gate);m
}
#[test]
fn all_derived_families_use_current_source_tier_including_metadata() {
    let s=storage();let gate=Arc::new(DerivationSyncStorage::with_source_access(s.clone(),Arc::new(|_,_|Ok(true))));let m=manifest(gate.clone());
    for tier in [0,16,32,48] {
        let id=source(s.as_ref(),tier);let r=result(&id);DerivationStore::new(s.clone()).stage(&r).unwrap();
        let fact=Uuid::new_v4().to_string();
        s.row_store().insert("kg_facts",fields(vec![("id",text(&fact)),("sourceDrawerID",text(&id))])).unwrap();
        let values=stored(s.as_ref(),"derivation_results",&r.result_id);
        let families=vec![
            ("derivation_results",values.clone()),
            ("derivation_result_parts",fields(vec![("result_id",text(&r.result_id)),("payload",TypedValue::Blob(b"private artifact".to_vec()))])),
            ("fact_derivation_bindings",fields(vec![("id",text(&fact)),("result_id",text(&r.result_id))])),
            ("kg_fact_canonical_values",fields(vec![("fact_id",text(&fact)),("canonical_payload",TypedValue::Blob(b"private canonical".to_vec()))])),
            ("kg_facts",fields(vec![("id",text(&fact)),("sourceDrawerID",text(&id))])),
            ("derivation_work_claims",fields(vec![("source_id",text(&id))])),
        ];
        for (table,row) in families {
            assert_eq!(gate.permits_outbound(table,&row).unwrap(),tier<=16);
            let outgoing=m.authorize_outbound(record(row,table,&r.result_id)).unwrap();
            assert_eq!(outgoing.values.is_some(),tier<=16);
            if tier>16 { assert_eq!(outgoing.event,SyncEventKind::Delete);assert!(outgoing.column_hlcs.is_none()); }
        }
        let mut forged=values;forged.insert("adjectiveBitmap".into(),TypedValue::Int(0));
        assert_eq!(gate.permits_outbound("derivation_results",&forged).unwrap(),tier<=16);
    }
}
#[test]
fn observer_retracts_revoked_source_and_cached_outbox_cannot_leak() {
    let s=storage();let gate=Arc::new(DerivationSyncStorage::with_source_access(s.clone(),Arc::new(|_,_|Ok(true))));let m=manifest(gate.clone());
    let restricted=source(s.as_ref(),32);let normal=source(s.as_ref(),0);
    let rx=gate.observer().observe("derivation_results",[StorageEvent::Insert,StorageEvent::Update,StorageEvent::Delete].into_iter().collect()).unwrap();
    let secret=result(&restricted);let allowed=result(&normal);let store=DerivationStore::new(s.clone());
    store.stage(&secret).unwrap();store.stage(&allowed).unwrap();
    let first=rx.recv_timeout(Duration::from_secs(2)).unwrap();
    assert_eq!(first.row_key,Uuid::parse_str(&allowed.result_id).ok());assert_eq!(first.event,StorageEvent::Insert);
    let cached=stored(s.as_ref(),"derivation_results",&allowed.result_id);
    s.row_store().update("drawers",fields(vec![("adjectiveBitmap",TypedValue::Int(32<<6))]),&eq("drawers","id",&normal)).unwrap();
    let mut found=false;
    for _ in 0..2 {
        let next=rx.recv_timeout(Duration::from_secs(2)).unwrap();assert_eq!(next.event,StorageEvent::Delete);assert!(next.values.is_none());
        if next.row_key==Uuid::parse_str(&allowed.result_id).ok(){found=true;break;}
    }
    assert!(found);assert!(m.authorize_outbound(record(cached.clone(),"derivation_results",&allowed.result_id)).unwrap().values.is_none());
    let predicate=eq("derivation_results","id",&allowed.result_id);
    assert_eq!(gate.row_store().delete_sync("derivation_results",&predicate).unwrap(),0);
    s.row_store().delete("drawers",&eq("drawers","id",&normal)).unwrap();
    assert!(!gate.permits_outbound("derivation_results",&cached).unwrap());
    assert_eq!(gate.row_store().delete_sync("derivation_results",&predicate).unwrap(),1);
}
#[test]
fn missing_sources_and_late_metadata_fail_closed() {
    let s=storage();let gate=DerivationSyncStorage::with_source_access(s.clone(),Arc::new(|_,_|Ok(true)));
    let unknown=Uuid::new_v4().to_string();let r=result(&unknown);DerivationStore::new(s.clone()).stage(&r).unwrap();
    assert!(!gate.permits_outbound("derivation_results",&stored(s.as_ref(),"derivation_results",&r.result_id)).unwrap());
    for (table,values) in [
        ("derivation_result_parts",fields(vec![("result_id",text(&unknown))])),
        ("fact_derivation_bindings",fields(vec![("id",text(&unknown)),("result_id",text(&r.result_id))])),
        ("kg_fact_canonical_values",fields(vec![("fact_id",text(&unknown))])),
        ("derivation_work_claims",fields(vec![("source_id",text(&unknown))])),
    ] { assert!(!gate.permits_outbound(table,&values).unwrap()); }
}
#[test]
fn current_grant_denial_overrides_eligible_tier_and_tombstones_still_propagate() {
    let s=storage();let granted=Arc::new(AtomicBool::new(true));let check=granted.clone();
    let gate=Arc::new(DerivationSyncStorage::with_source_access(s.clone(),Arc::new(move|_,_|Ok(check.load(Ordering::SeqCst)))));
    let id=source(s.as_ref(),16);let r=result(&id);DerivationStore::new(s.clone()).stage(&r).unwrap();
    let m=manifest(gate.clone());let cached=record(stored(s.as_ref(),"derivation_results",&r.result_id),"derivation_results",&r.result_id);
    assert!(m.authorize_outbound(cached.clone()).unwrap().values.is_some());
    granted.store(false,Ordering::SeqCst);
    let denied=m.authorize_outbound(cached).unwrap();assert!(denied.values.is_none());assert_eq!(denied.sync_deleted,Some(true));
    assert_eq!(m.authorize_outbound(denied).unwrap().event,SyncEventKind::Delete);
    assert!(gate.permits_outbound("model_provider_registrations",&BTreeMap::new()).unwrap());
}
fn drawer(s:&dyn Storage,id:&str,bitmap:i64) {
    s.row_store().insert("drawers",fields(vec![("id",text(id)),("content",text("Private source body")),
        ("adjectiveBitmap",TypedValue::Int(bitmap))])).unwrap();
}
#[test]
fn permits_outbound_finds_the_source_under_either_spelling() {
    let id=Uuid::new_v4().to_string();
    let (lower,upper)=(id.to_lowercase(),id.to_uppercase());
    // (case, stored drawers as (id, adjectiveBitmap), sourceDrawerID named, expected)
    let cases:Vec<(&str,Vec<(&str,i64)>,&str,bool)>=vec![
        ("stored lowercase, named uppercase",vec![(&lower,0)],&upper,true),
        ("stored uppercase, named lowercase",vec![(&upper,0)],&lower,true),
        ("both spellings stored, uppercase tombstoned",vec![(&lower,0),(&upper,33)],&lower,false),
        ("non-UUID text matches as given",vec![("Source-A",0)],"source-a",false),
    ];
    let mut wrong=Vec::new();
    for (case,drawers,named,expected) in cases {
        let s=storage();let gate=DerivationSyncStorage::with_source_access(s.clone(),Arc::new(|_,_|Ok(true)));
        for (stored_id,bitmap) in drawers { drawer(s.as_ref(),stored_id,bitmap); }
        let values=fields(vec![("id",text(&Uuid::new_v4().to_string())),("sourceDrawerID",text(named))]);
        let got=gate.permits_outbound("kg_facts",&values);
        if !matches!(got,Ok(v) if v==expected) { wrong.push(format!("{case}: expected Ok({expected}), got {got:?}")); }
    }
    assert!(wrong.is_empty(),"{wrong:#?}");
}
#[test]
fn permits_outbound_refuses_a_source_the_access_check_denies() {
    let s=storage();let gate=DerivationSyncStorage::with_source_access(s.clone(),Arc::new(|_,_|Ok(false)));
    let id=Uuid::new_v4().to_string();drawer(s.as_ref(),&id,0);
    let values=fields(vec![("id",text(&Uuid::new_v4().to_string())),("sourceDrawerID",text(&id))]);
    assert!(matches!(gate.permits_outbound("kg_facts",&values),Ok(false)));
}
#[test]
fn delete_sync_preserves_rows_of_a_refused_source_under_either_spelling() {
    let s=storage();let gate=DerivationSyncStorage::with_source_access(s.clone(),Arc::new(|_,_|Ok(true)));
    let id=Uuid::new_v4().to_string();drawer(s.as_ref(),&id.to_lowercase(),32<<6);
    let fact=Uuid::new_v4().to_string();
    s.row_store().insert("kg_facts",fields(vec![("id",text(&fact)),("sourceDrawerID",text(&id.to_uppercase()))])).unwrap();
    let predicate=eq("kg_facts","id",&fact);
    assert_eq!(gate.row_store().delete_sync("kg_facts",&predicate).unwrap(),0,"a refused source's row is not deleted");
    assert_eq!(s.row_store().count("kg_facts",Some(&predicate)).unwrap(),1,"the kg_facts row stays");
}
