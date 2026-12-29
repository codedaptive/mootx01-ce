//! A long capture folds on a SQLite estate, and an oversized revision defers the
//! lexicon (workLimit) without rolling back the canonical source write. The
//! helpers are copies of tests/p06_wing_lexicon_tests.rs's, which the unit
//! program keeps for its own tests.
use std::sync::Arc;

use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit_providers::wing_lexicon_store::{
    WingLexiconChange, WingLexiconDocument, WingLexiconError, WingLexiconStore,
};
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use uuid::Uuid;

use crate::scratch::ScratchDir;

const WING: &str = "2f17c1ab-86b5-48a1-9d46-80e077660701";
const NOW: i64 = 1_790_000_000;

fn doc(id: &str, revision: i64, text: &str) -> WingLexiconDocument {
    WingLexiconDocument {
        id: id.into(), revision, digest: format!("{}{}", id, revision), text: text.into(),
        raw_state: 0, raw_sensitivity: 0,
    }
}

fn change(source_id: &str, previous: Option<&WingLexiconDocument>, current: Option<&WingLexiconDocument>) -> WingLexiconChange {
    WingLexiconChange { source_id: source_id.into(), previous: previous.cloned(), current: current.cloned() }
}

fn cohort(rewritten: bool) -> Vec<WingLexiconDocument> {
    vec![
        doc("source-a", if rewritten { 2 } else { 1 },
            if rewritten { "anchor berry bright" } else { "anchor apple bright" }),
        doc("source-b", 1, "anchor apple calm"),
        doc("source-c", 1, "anchor apple clear"),
    ]
}

fn mutation(id: &str, previous: Option<&WingLexiconDocument>, current: Option<&WingLexiconDocument>) -> WingLexiconChange {
    WingLexiconChange { source_id: id.into(), previous: previous.cloned(), current: current.cloned() }
}

/// Fold `changes` in ONE call inside one transaction of `storage`.
fn fold(store: &WingLexiconStore, storage: &Arc<dyn Storage>, changes: &[WingLexiconChange], now: i64) {
    let mut block = |tx: &dyn persistence_kit::StorageTransaction| {
        store.fold_mutations(WING, changes, now, &tx.row_store())
            .map_err(|e| persistence_kit::StorageError::BackendError { underlying: e.to_string() })
    };
    storage.transaction(persistence_kit::IsolationLevel::Serializable, &mut block).unwrap();
}

#[test]
fn sqlite_long_capture_folds_and_work_limit_defers_without_rolling_back_source() {
    use persistence_kit::{SqliteStorage,SchemaDeclaration,TableDeclaration,ColumnDeclaration,IsolationLevel,
        Column,StoragePredicate,TypedValue,StorageError};
    use std::collections::BTreeMap;
    let scratch=ScratchDir::new("p06-long");
    let storage:Arc<dyn Storage>=Arc::new(SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
        BackendConfiguration::Sqlite {path:scratch.file("estate.sqlite"),busy_timeout_secs:5.0})).unwrap());
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).unwrap();
    storage.migrate(&WingLexiconStore::payload_schema_declaration()).unwrap();
    storage.migrate(&SchemaDeclaration::new("P06CanonicalFixture",1,vec![TableDeclaration::new("canonical_source",
        vec![ColumnDeclaration::text("id"),ColumnDeclaration::text("content")],vec!["id".into()])])).unwrap();
    let store=WingLexiconStore::new(storage.clone());
    let counts=CorpusProviderCountsStore::new(storage.clone());
    let model=WingLexiconStore::model_id(WING).unwrap();
    let long=doc("long",1,&"orchard apricot ".repeat(2300));
    let huge=doc("long",2,&"orchard apricot ".repeat(65000));
    let capture=|previous:Option<&WingLexiconDocument>,current:&WingLexiconDocument| {
        storage.transaction(IsolationLevel::Serializable,&mut |tx| {
            let rows=tx.row_store();
            rows.upsert("canonical_source",BTreeMap::from([("id".into(),TypedValue::Text(current.id.clone())),
                ("content".into(),TypedValue::Text(current.text.clone()))]),&["id".into()])?;
            store.fold_mutations(WING,&[change(&current.id,previous,Some(current))],NOW,&rows)
                .map_err(|e|StorageError::BackendError {underlying:e.to_string()})
        }).unwrap();
    };
    capture(None,&long);
    let references=counts.references(&model,"wing-lexicon-current-v1").unwrap();
    assert_eq!(references.len(),1);assert_eq!(references[0].revision,1);
    let mut initial=cohort(false);initial.push(long.clone());
    assert!(store.rebuild(WING,"initial",&initial,NOW,8,||Ok(true)).unwrap().completed);
    let before=counts.load(&model,"wing-lexicon-current-v1").unwrap().unwrap();
    capture(Some(&long),&huge);
    let canonical=storage.row_store().query("canonical_source",None,&[],Some(1),None).unwrap();
    assert_eq!(canonical[0].get("content"),Some(&TypedValue::Text(huge.text.clone())));
    let after=counts.load(&model,"wing-lexicon-current-v1").unwrap().unwrap();
    let before_json:serde_json::Value=serde_json::from_slice(&before.counts).unwrap();
    let after_json:serde_json::Value=serde_json::from_slice(&after.counts).unwrap();
    assert_eq!(before_json["pairs"],after_json["pairs"]);assert_eq!(before.document_count,after.document_count);
    assert_eq!(after_json["reason"],"workLimit");assert_eq!(after_json["dirty"],true);
    assert!(!counts.references(&model,"wing-lexicon-current-v1").unwrap().iter().any(|r|r.content_id=="long"));
    assert!(matches!(store.neighbours(WING,"apple",8),Err(WingLexiconError::Dirty)));
    // A wing marked workLimit stays workLimit through later folds until a
    // complete rebuild: no delta is applied to counts that are already behind.
    fold(&store,&storage,&[mutation("other",None,Some(&doc("other",1,"anchor apple fresh")))],NOW);
    let still:serde_json::Value=serde_json::from_slice(&counts.load(&model,"wing-lexicon-current-v1").unwrap().unwrap().counts).unwrap();
    assert_eq!(still["reason"],"workLimit");assert_eq!(still["pairs"],after_json["pairs"]);
    let mut oversized=cohort(false);oversized.push(huge.clone());
    assert_eq!(store.rebuild(WING,"oversized",&oversized,NOW,8,||Ok(true)),Err(WingLexiconError::WorkLimit));
    storage.transaction(IsolationLevel::Serializable,&mut |tx| {
        let rows=tx.row_store();
        rows.delete("canonical_source",&StoragePredicate::Eq(Column::new("canonical_source","id"),TypedValue::Text("long".into())))?;
        store.fold_mutations(WING,&[change("long",Some(&huge),None)],NOW,&rows)
            .map_err(|e|StorageError::BackendError {underlying:e.to_string()})
    }).unwrap();
    assert!(store.rebuild(WING,"removed",&cohort(false),NOW,8,||Ok(true)).unwrap().completed);
    let current=counts.load(&model,"wing-lexicon-current-v1").unwrap().unwrap();
    let current_json:serde_json::Value=serde_json::from_slice(&current.counts).unwrap();
    assert!(current_json["pairs"].get("orchard").is_none());assert_eq!(current.document_count,3);
    assert!(store.is_current(WING,"removed").unwrap());
}
