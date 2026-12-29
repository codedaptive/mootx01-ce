// codechi:test rit
//! An update that changes only columns the derivation sync declaration excludes
//! (`derivation_results.quality_rank`) leaves the derived observer with no
//! outgoing change, even when its source drawer is gone; an update that also
//! changes a synced column is still retracted with a tombstone.

use std::{collections::BTreeMap, sync::Arc, time::Duration};
use genius_locus_kit::{derivation_sync_storage::DerivationSyncStorage, derivations::*};
use persistence_kit::{*, inmemory::InMemoryStorage};
use uuid::Uuid;

fn storage() -> Arc<dyn Storage> {
    let s: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(),BackendConfiguration::InMemory)));
    s.open(&SchemaDeclaration::new("LocalOnlyUpdateSources",1,vec![TableDeclaration::new("drawers",
        vec![ColumnDeclaration::text("id"),ColumnDeclaration::text("content"),ColumnDeclaration::int("adjectiveBitmap")],
        vec!["id".into()])])).unwrap();
    s.open(&DerivationStore::schema_declaration()).unwrap(); s
}
/// Stages a result for a fresh eligible source drawer; returns (source id, result id).
fn staged(s:&Arc<dyn Storage>)->(String,String) {
    let id=Uuid::new_v4().to_string();
    s.row_store().insert("drawers",BTreeMap::from([("id".into(),text(&id)),
        ("content".into(),text("Private source body")),("adjectiveBitmap".into(),TypedValue::Int(0))])).unwrap();
    let result=DerivationResult::new(WorkKey::new(SourceRevision::new("estate",&id,
        DerivationIdentity::content_digest("Private source body"),"kind:0"),"fact-extraction","recipe","catalog","1"),
        "device","package","provider","quality",DerivationOutcome::CompleteEmpty,
        DerivationCoverage::new(vec!["shape".into()],BTreeMap::new(),vec![],true,None),vec![],1).unwrap();
    DerivationStore::new(s.clone()).stage(&result).unwrap();
    (id,result.result_id)
}
fn text(v:&str)->TypedValue{TypedValue::Text(v.into())}
fn eq(table:&str,column:&str,value:&str)->StoragePredicate {
    StoragePredicate::Eq(Column::new(table,column),text(value))
}

#[test]
fn observer_drops_updates_that_change_only_excluded_columns() {
    // (case, update written after the source drawer is deleted, expect the tombstone first)
    let cases:Vec<(&str,Vec<(&str,TypedValue)>,bool)>=vec![
        ("only quality_rank changes",vec![("quality_rank",TypedValue::Int(3))],false),
        ("quality_rank rewritten to its stored value (no column changes)",vec![("quality_rank",TypedValue::Null)],false),
        ("quality_rank and the synced outcome change",vec![("quality_rank",TypedValue::Int(3)),("outcome",text("changed"))],true),
    ];
    let mut wrong=Vec::new();
    for (case,update,tombstone_first) in cases {
        let s=storage();let gate=DerivationSyncStorage::with_source_access(s.clone(),Arc::new(|_,_|Ok(true)));
        let (source,result)=staged(&s);
        s.row_store().delete("drawers",&eq("drawers","id",&source)).unwrap();
        let rx=gate.observer().observe("derivation_results",
            [StorageEvent::Insert,StorageEvent::Update,StorageEvent::Delete].into_iter().collect()).unwrap();
        s.row_store().update("derivation_results",update.into_iter().map(|(k,v)|(k.to_string(),v)).collect(),
            &eq("derivation_results","id",&result)).unwrap();
        // The marker: the insert of a result staged for an eligible source, which the observer always forwards, after anything
        // the update produced, so the wait below ends on the first event. The 10 s bound only turns a silent observer into a
        // failure instead of a hang; a passing run never waits on it.
        let (_,marker)=staged(&s);
        let (expected_key,expected_event)=if tombstone_first { (&result,StorageEvent::Delete) } else { (&marker,StorageEvent::Insert) };
        let first=rx.recv_timeout(Duration::from_secs(10)).unwrap_or_else(|e| panic!(
            "{case}: the observer emitted no event within 10 s (neither the update nor the marker insert): {e:?}"));
        if first.row_key!=Uuid::parse_str(expected_key).ok() || first.event!=expected_event {
            wrong.push(format!("{case}: expected {expected_event:?} of {expected_key} first, got {first:?}"));
        }
    }
    assert!(wrong.is_empty(),"{wrong:#?}");
}
