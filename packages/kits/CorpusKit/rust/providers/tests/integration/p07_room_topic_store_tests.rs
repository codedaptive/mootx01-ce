// codechi:test zit
use corpus_kit::basis_store::BasisStore;
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit_providers::room_topic_store::*;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage, Column, StoragePredicate, TypedValue};
use serde::Deserialize;
use std::{collections::HashSet, sync::{Arc, atomic::AtomicBool}};
use synapsekit::{VectorKind, VectorStore};
use uuid::Uuid;

use crate::scratch;
use scratch::ScratchDir;

const NOW: i64 = 1_790_000_000_000;
#[derive(Deserialize)] #[serde(rename_all="camelCase")]
struct Source { id:String, #[serde(rename="chestID")] chest_id:String, text:String, raw_state:i64, raw_sensitivity:i64 }
impl Source { fn document(&self)->RoomTopicDocument { RoomTopicDocument {id:self.id.clone(),chest_id:self.chest_id.clone(),revision:1,
    digest:format!("fixture-v1/{}/{}",self.id,self.text),text:self.text.clone(),raw_state:self.raw_state,raw_sensitivity:self.raw_sensitivity} } }
#[derive(Deserialize)] #[serde(rename_all="camelCase")]
struct Fixture { #[serde(rename="roomID")] room_id:String, #[serde(rename="otherRoomID")] other_room_id:String, query:String,
    rank:usize,max_iterations:usize,minimum_sources:usize,seed:u64,maximum_normalized_reconstruction_error:f64,numeric_matrix:Vec<Vec<f64>>,
    sources:Vec<Source>,excluded_sources:Vec<Source>,#[serde(rename="expectedFirstChestID")] expected_first_chest_id:String,
    admitted_vocabulary:Vec<String>,reliability_labels:Vec<String>,limit:usize }
impl Fixture {
    fn documents(&self)->Vec<RoomTopicDocument> {self.sources.iter().map(Source::document).collect()}
    fn allowed(&self)->HashSet<String> {self.sources.iter().map(|s|s.id.clone()).collect()}
    fn options(&self)->RoomTopicBuildOptions {RoomTopicBuildOptions {rank:self.rank,max_iterations:self.max_iterations,seed:self.seed,
        minimum_sources:self.minimum_sources,..Default::default()}}
}
fn fixture()->Fixture {serde_json::from_str(include_str!("../../../../../GeniusLocusKit/Tests/Fixtures/adr032033/P07-room-topics.json")).unwrap()}
/// An on-disk estate configuration and the guard that removes its directory.
fn configuration()->(EstateConfiguration,ScratchDir) {let scratch=ScratchDir::new("p07-topics");
    (EstateConfiguration::new(Uuid::new_v4(),BackendConfiguration::Sqlite {
    path:scratch.file("estate.sqlite"),busy_timeout_secs:5.}),scratch)}
fn open(config:EstateConfiguration)->(Arc<dyn Storage>,Arc<VectorStore>) {
    let storage:Arc<dyn Storage>=Arc::new(SqliteStorage::new(config).unwrap());
    let vectors=VectorStore::open_shared(storage.clone()).unwrap();
    storage.migrate(&BasisStore::schema_declaration()).unwrap();
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).unwrap();(storage,vectors)
}

#[test]
fn fit_rank_labels_and_durable_generation() {
    let f=fixture();let(config,_scratch)=configuration();let(storage,vectors)=open(config.clone());
    let store=RoomTopicStore::new(storage.clone(),vectors.clone());let documents=f.documents();let allowed=f.allowed();
    let built=store.build(&f.room_id,"fixture-membership-v1",&documents,&f.options(),NOW,||Ok(true),&AtomicBool::new(false)).unwrap();
    assert!(built.completed);assert_eq!(built.covered,f.sources.len());assert_eq!(built.rank,f.rank);
    assert!(built.iterations>0 && built.iterations<=f.max_iterations);
    let generation=built.new_generation.unwrap();assert!(!generation.is_empty());
    let error=f64::from(built.reconstruction_error);let cells:usize=f.numeric_matrix.iter().map(Vec::len).sum();
    let energy:f64=f.numeric_matrix.iter().flatten().map(|x|x*x).sum();
    assert!(error.is_finite() && error>=0.);
    assert!(error*error*cells as f64/energy<=f.maximum_normalized_reconstruction_error,
        "reconstruction tolerance does not depend on topic column permutation");
    let read=store.query(&f.room_id,&f.query,f.limit,&documents,Some(&allowed)).unwrap().unwrap();
    assert_eq!(read.generation,generation);assert_eq!(read.rank,f.rank);assert_eq!(read.model_id,format!("nmf-v1/{}",f.room_id));
    assert_eq!(read.chests.first().unwrap().chest_id,f.expected_first_chest_id);
    assert!(read.chests.iter().all(|c|c.score.is_finite() && c.score>=0. && c.source_ids.iter().all(|id|allowed.contains(id))));
    let labels:HashSet<_>=read.topics.iter().flat_map(|t|t.labels.iter().cloned()).collect();
    let vocabulary:HashSet<_>=f.admitted_vocabulary.iter().cloned().collect();
    assert!(!labels.is_empty() && labels.is_subset(&vocabulary));assert!(f.reliability_labels.iter().any(|label|labels.contains(label)));
    for chest in f.sources.iter().map(|s|&s.chest_id).collect::<HashSet<_>>() {
        let rows=storage.row_store().query("vectors",Some(&StoragePredicate::all(vec![
            StoragePredicate::Eq(Column::new("vectors","item_id"),TypedValue::Text(chest.clone())),
            StoragePredicate::Eq(Column::new("vectors","model_id"),TypedValue::Text(read.model_id.clone()))])),&[],None,None).unwrap();
        assert_eq!(rows.len(),1);let payload=vectors.get_payload(chest,3,&read.model_id).unwrap().unwrap();
        assert_eq!(payload.kind,VectorKind::Container);assert_eq!(payload.dim as usize,f.rank);
    }
    for source in &f.sources {
        let rows=storage.row_store().query("vectors",Some(&StoragePredicate::all(vec![
            StoragePredicate::Eq(Column::new("vectors","item_id"),TypedValue::Text(source.id.clone())),
            StoragePredicate::Eq(Column::new("vectors","model_id"),TypedValue::Text(read.model_id.clone()))])),&[],None,None).unwrap();
        assert!(rows.is_empty(),"no per-source NMF vector family");
    }
    storage.close().unwrap();drop(store);drop(vectors);drop(storage);
    let(storage,vectors)=open(config);let reopened=RoomTopicStore::new(storage.clone(),vectors);
    let restored=reopened.query(&f.room_id,&f.query,f.limit,&documents,Some(&allowed)).unwrap().unwrap();
    assert_eq!(restored.generation,generation);
    assert_eq!(restored.chests.iter().map(|c|&c.chest_id).collect::<Vec<_>>(),read.chests.iter().map(|c|&c.chest_id).collect::<Vec<_>>());
    assert_eq!(restored.topics.iter().map(|t|&t.labels).collect::<Vec<_>>(),read.topics.iter().map(|t|&t.labels).collect::<Vec<_>>());
    storage.close().unwrap();
}

#[test]
fn source_changes_invalidate_whole_room() {
    let f=fixture();let(config,_scratch)=configuration();let(storage,vectors)=open(config);let store=RoomTopicStore::new(storage.clone(),vectors);
    let docs=f.documents();let allowed=f.allowed();
    assert!(store.build(&f.room_id,"v1",&docs,&f.options(),NOW,||Ok(true),&AtomicBool::new(false)).unwrap().completed);
    let mut rewrite=docs.clone();rewrite[0].revision=2;rewrite[0].digest="changed-v2".into();rewrite[0].text="revised vocabulary".into();
    let mut private=docs.clone();private[0].revision=2;private[0].digest="changed-v2".into();private[0].raw_sensitivity=32;
    let mut rebin=docs.clone();rebin[0].revision=2;rebin[0].digest="changed-v2".into();rebin[0].chest_id=docs[3].chest_id.clone();
    let mut state=docs.clone();state[0].raw_state=1;
    let mut tier=docs.clone();tier[0].raw_sensitivity=16;
    let mut failures=Vec::new();
    for (name,current) in [("rewrite",rewrite),("removed",docs[1..].to_vec()),("private",private),
        ("rebin",rebin),("state 1",state),("tier 16",tier)] {
        if store.query(&f.room_id,&f.query,f.limit,&current,Some(&allowed)).unwrap().is_some() {failures.push(name);}
    }
    strip_member_metadata(&storage,&f.room_id,&["state","tier"]);
    if store.query(&f.room_id,&f.query,f.limit,&docs,Some(&allowed)).unwrap().is_some() {failures.push("missing stored state and tier");}
    assert!(store.query(&f.other_room_id,&f.query,f.limit,&docs,Some(&allowed)).unwrap().is_none());storage.close().unwrap();
    assert!(failures.is_empty(),"basis unexpectedly available: {failures:?}");
}

#[test]
fn interrupted_build_and_minimum_floor() {
    let f=fixture();let(config,_scratch)=configuration();let(storage,vectors)=open(config);let store=RoomTopicStore::new(storage.clone(),vectors);
    let docs=f.documents();let allowed=f.allowed();let short=&docs[..f.minimum_sources-1];
    let under=store.build(&f.room_id,"under-floor",short,&f.options(),NOW,||Ok(true),&AtomicBool::new(false)).unwrap();
    assert!(!under.completed && under.new_generation.is_none());assert!(store.query(&f.room_id,&f.query,f.limit,short,Some(&allowed)).unwrap().is_none());
    let initial=store.build(&f.room_id,"v1",&docs,&f.options(),NOW,||Ok(true),&AtomicBool::new(false)).unwrap();let old=initial.new_generation.unwrap();
    for cancellation in [true,false] {
        let refused=store.build(&f.room_id,"attempt-v2",&docs,&f.options(),NOW+1000,||Ok(cancellation),&AtomicBool::new(cancellation)).unwrap();
        assert!(!refused.completed && refused.new_generation.is_none());
        assert_eq!(store.query(&f.room_id,&f.query,f.limit,&docs,Some(&allowed)).unwrap().unwrap().generation,old);
    }
    storage.close().unwrap();
}

#[test]
fn private_cohort_and_authorized_evidence() {
    let f=fixture();let(config,_scratch)=configuration();let(storage,vectors)=open(config);let store=RoomTopicStore::new(storage.clone(),vectors);
    let docs=f.documents();
    for excluded in &f.excluded_sources {
        let mut contaminated=docs.clone();contaminated.push(excluded.document());
        assert!(store.build(&f.room_id,"private-cohort",&contaminated,&f.options(),NOW,||Ok(true),&AtomicBool::new(false)).is_err());
    }
    store.build(&f.room_id,"v1",&docs,&f.options(),NOW,||Ok(true),&AtomicBool::new(false)).unwrap();
    let only_orchard:HashSet<_>=f.sources.iter().filter(|s|s.chest_id!=f.expected_first_chest_id).map(|s|s.id.clone()).collect();
    let read=store.query(&f.room_id,&f.query,1,&docs,Some(&only_orchard)).unwrap().unwrap();
    assert!(read.chests.iter().all(|c|c.chest_id!=f.expected_first_chest_id && c.source_ids.iter().all(|id|only_orchard.contains(id))));
    assert!(store.query(&f.room_id,&f.query,f.limit,&docs,Some(&HashSet::new())).unwrap().unwrap().chests.is_empty());
    storage.close().unwrap();
}

#[test]
fn membership_drift_uses_ten_percent_and_rebin_is_immediate() {
    let f = fixture(); let (config, _scratch) = configuration(); let (storage, vectors) = open(config);
    let store = RoomTopicStore::new(storage.clone(), vectors);
    let source = f.documents();
    let documents: Vec<_> = (0..20).map(|i| { let mut row = source[i % source.len()].clone();
        row.id = format!("member-{i}"); row.digest = format!("v1-{i}"); row }).collect();
    assert!(store.build(&f.room_id, "twenty", &documents, &f.options(), NOW, || Ok(true), &AtomicBool::new(false)).unwrap().completed);
    let mut added = documents.clone(); let mut row = documents[0].clone(); row.id = "new-1".into(); added.push(row.clone());
    let one_added = added.clone(); row.id = "new-2".into(); added.push(row);
    let mut moved = documents.clone(); moved[0].chest_id = "moved-chest".into();
    let mut state = documents.clone(); state[0].raw_state = 1;
    let mut tier = documents.clone(); tier[0].raw_sensitivity = 16;
    let mut repeated = documents[0].clone(); repeated.raw_state = 1;
    let mut repeated_last = documents.clone(); repeated_last.push(repeated.clone());
    let mut repeated_first = vec![repeated]; repeated_first.extend(documents.clone());
    let mut failures = Vec::new();
    for (name, current, expected) in [("one added", one_added, false), ("two added", added, true),
        ("one removed", documents[1..].to_vec(), true), ("rebin", moved, true),
        ("state changed", state, true), ("tier changed", tier, true),
        ("repeated id changed last", repeated_last, true), ("repeated id original last", repeated_first, false)] {
        if store.needs_rebuild(&f.room_id, &current).unwrap() != expected { failures.push((name, "needs_rebuild")); }
        if store.query(&f.room_id, &f.query, f.limit, &current, None).unwrap().is_none() != expected {
            failures.push((name, "query"));
        }
    }
    strip_member_metadata(&storage, &f.room_id, &["state", "tier"]);
    if !store.needs_rebuild(&f.room_id, &documents).unwrap() { failures.push(("legacy basis without state and tier", "needs_rebuild")); }
    storage.close().unwrap();
    for field in ["state", "tier"] {
        let (storage, vectors) = in_memory(); let store = RoomTopicStore::new(storage.clone(), vectors);
        assert!(store.build(&f.room_id, "twenty", &documents, &f.options(), NOW, || Ok(true), &AtomicBool::new(false)).unwrap().completed);
        strip_member_metadata(&storage, &f.room_id, &[field]);
        if !store.needs_rebuild(&f.room_id, &documents).unwrap() { failures.push((field, "needs_rebuild")); }
        if store.query(&f.room_id, &f.query, f.limit, &documents, None).unwrap().is_some() { failures.push((field, "query")); }
    }
    assert!(failures.is_empty(), "unexpected rebuild decisions: {failures:?}");
}

fn in_memory()->(Arc<dyn Storage>,Arc<VectorStore>) {
    let storage:Arc<dyn Storage>=Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(),BackendConfiguration::InMemory)));
    let vectors=VectorStore::open_shared(storage.clone()).unwrap();
    storage.migrate(&BasisStore::schema_declaration()).unwrap();
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).unwrap();(storage,vectors)
}
fn member(id:&str,chest_id:&str)->RoomTopicMembershipRow {
    RoomTopicMembershipRow{id:id.into(),chest_id:chest_id.into(),raw_state:0,raw_sensitivity:0}
}
fn strip_member_metadata(storage:&Arc<dyn Storage>,room_id:&str,fields:&[&str]) {
    let model=RoomTopicStore::model_id(room_id).unwrap();
    let rows=storage.row_store().query("vector_generations",Some(&StoragePredicate::Eq(Column::new("vector_generations","model_id"),
        TypedValue::Text(model.clone()))),&[],Some(1),None).unwrap();
    let Some(TypedValue::Int(serving))=rows[0].get("serving_generation") else { panic!("no serving generation") };
    let basis=BasisStore::new(storage.clone());let mut row=basis.load(&format!("{model}@{serving}"),"1.1.0").unwrap().unwrap();
    let mut payload:serde_json::Value=serde_json::from_slice(&row.basis).unwrap();
    for m in payload["members"].as_array_mut().unwrap() {let m=m.as_object_mut().unwrap();for field in fields {m.remove(*field);}}
    row.basis=serde_json::to_vec(&payload).unwrap();basis.upsert(&row).unwrap();
}

#[test]
fn membership_needs_rebuild() {
    let f=fixture();let(storage,vectors)=in_memory();let store=RoomTopicStore::new(storage.clone(),vectors);
    let source=f.documents();
    let documents:Vec<_>=(0..20).map(|i| {let mut row=source[i%source.len()].clone();
        row.id=format!("member-{i}");row.digest=format!("v1-{i}");row.raw_state=0;row.raw_sensitivity=0;row}).collect();
    assert!(store.build(&f.room_id,"twenty",&documents,&f.options(),NOW,||Ok(true),&AtomicBool::new(false)).unwrap().completed);
    let same:Vec<_>=documents.iter().map(|d|member(&d.id,&d.chest_id)).collect();
    let chest=documents[0].chest_id.clone();
    let with=|edit:&dyn Fn(&mut Vec<RoomTopicMembershipRow>)|{let mut rows=same.clone();edit(&mut rows);rows};
    let cases:Vec<(&str,&str,Vec<RoomTopicMembershipRow>,bool)>=vec![
        ("no basis, two rows",&f.other_room_id,same[..2].to_vec(),false),
        ("no basis, three rows",&f.other_room_id,same[..3].to_vec(),true),
        ("identical membership",&f.room_id,same.clone(),false),
        ("one new id",&f.room_id,with(&|r|r.push(member("new-1",&chest))),false),
        ("two new ids",&f.room_id,with(&|r|{r.push(member("new-1",&chest));r.push(member("new-2",&chest));}),true),
        ("one removed id",&f.room_id,same[1..].to_vec(),true),
        ("two removed ids",&f.room_id,same[2..].to_vec(),true),
        ("chest moved",&f.room_id,with(&|r|r[0].chest_id="moved-chest".into()),true),
        ("state changed",&f.room_id,with(&|r|r[0].raw_state=1),true),
        ("tier changed",&f.room_id,with(&|r|r[0].raw_sensitivity=16),true),
    ];
    let mut failures=Vec::new();
    for (name,room,rows,expected) in cases {
        if store.membership_needs_rebuild(room,&rows).unwrap()!=expected {failures.push(name);}
    }
    strip_member_metadata(&storage,&f.room_id,&["state","tier"]);
    if !store.membership_needs_rebuild(&f.room_id,&same).unwrap() {failures.push("legacy basis without state and tier");}
    for field in ["state","tier"] {
        let(storage,vectors)=in_memory();let store=RoomTopicStore::new(storage.clone(),vectors);
        assert!(store.build(&f.room_id,"twenty",&documents,&f.options(),NOW,||Ok(true),&AtomicBool::new(false)).unwrap().completed);
        strip_member_metadata(&storage,&f.room_id,&[field]);
        if !store.membership_needs_rebuild(&f.room_id,&same).unwrap() {failures.push(field);}
    }
    assert!(failures.is_empty(),"unexpected membership decisions: {failures:?}");
}
