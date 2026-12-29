// codechi:test rit
//! P03 identity/acceptance parity. Goldens come from the shared contract fixture.
use genius_locus_kit::derivations::*;
use fact_extraction_kit::FactExtractionOutcome;
use corpus_kit::{CorpusContentEngine, CorpusContentStore, CorpusDocumentStore, EmbeddingModelConfig, ProviderScope, ProviderScopeKind, ScopedModelID, SignalSpace};
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, IsolationLevel, SqliteStorage, Storage};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, sync::Arc};
use uuid::Uuid;

fn fixture() -> Value { serde_json::from_str(include_str!("../../Tests/Fixtures/adr032033/P03-identity-acceptance.json")).unwrap() }
fn s<'a>(v: &'a Value, key: &str) -> &'a str { v[key].as_str().unwrap() }
fn revision(f: &Value) -> SourceRevision { serde_json::from_value(f["sourceRevision"].clone()).unwrap() }
fn work(f: &Value) -> WorkKey {
    let w = &f["workFields"];
    WorkKey::new(revision(f),s(w,"taskId"),s(w,"semanticRecipeId"),s(w,"catalogId"),s(w,"targetPolicyRevision"))
}
fn whole(f: &Value) -> DerivationCoverage {
    let shapes: Vec<String> = serde_json::from_value(f["requestedShapeIds"].clone()).unwrap();
    let n = f["sourceByteCount"].as_i64().unwrap();
    DerivationCoverage::new(shapes.clone(),shapes.into_iter().map(|id|(id,vec![SourceByteRange::new(0,n)])).collect(),vec![],true,None)
}
fn result(f: &Value, coverage: Option<DerivationCoverage>) -> DerivationResult {
    let g = &f["resultGolden"]; let a = &f["artifact"];
    DerivationResult::new(work(f),s(g,"producerDeviceId"),s(g,"packageId"),s(g,"providerRecipeId"),s(g,"qualityProfileId"),
        DerivationOutcome::CompleteWithResults,coverage.unwrap_or_else(||whole(f)),vec![DerivationArtifactRef::new(
            s(a,"artifactId"),s(a,"kind"),1,s(a,"digest"),a["byteCount"].as_i64().unwrap(),1)],g["createdAt"].as_i64().unwrap()).unwrap()
}
fn policy(f: &Value) -> DerivationAcceptancePolicy {
    let w = work(f); DerivationAcceptancePolicy::new(w.task_id,w.semantic_recipe_id,w.catalog_id,w.target_policy_revision,
        BTreeMap::from([("small-qualified".into(),1),("large-qualified".into(),2)]))
}
fn snapshot(f: &Value) -> DerivationSourceSnapshot { DerivationSourceSnapshot::new(revision(f),s(f,"sourceText"),true,true) }
fn validator(f: &Value) -> impl Fn(&DerivationResult,&BTreeMap<String,Vec<u8>>,&DerivationSourceSnapshot)->Result<bool,DerivationStoreError> + Send + Sync {
    let id = s(&f["artifact"],"artifactId").to_string(); let bytes = s(&f["artifact"],"text").as_bytes().to_vec();
    move |result,artifacts,_| Ok(result.artifact_refs.iter().all(|a|a.kind=="fixture.payload.v1") && artifacts==&BTreeMap::from([(id.clone(),bytes.clone())]))
}
fn backing() -> Arc<dyn Storage> {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&DerivationStore::schema_declaration()).unwrap(); storage
}
fn commit(preparation: &DerivationPreparation, source: &DerivationSourceSnapshot, storage: &dyn Storage) -> DerivationDisposition {
    let prepared = preparation.prepared.as_ref().expect("validated preparation");
    let mut result = None;
    storage.transaction(IsolationLevel::Serializable,&mut |tx| {
        result=Some(DerivationStore::commit(prepared,source,tx.row_store().as_ref()).expect("commit")); Ok(())
    }).unwrap(); result.unwrap()
}

#[test]
fn canonical_identity_goldens() {
    let f = fixture();
    for source in [&f,&f["unicodeIdentity"]] {
        assert_eq!(s(source,"sourceText").len(),source["sourceByteCount"].as_u64().unwrap() as usize);
        assert_eq!(DerivationIdentity::content_digest(s(source,"sourceText")),revision(source).content_digest);
        assert_eq!(revision(source).canonical_data().unwrap(),s(source,"sourceCanonicalJSON").as_bytes());
        assert_eq!(revision(source).digest().unwrap(),s(source,"sourceDigest"));
        assert_eq!(work(source).canonical_data().unwrap(),s(source,"workCanonicalJSON").as_bytes());
        assert_eq!(work(source).digest().unwrap(),s(source,"workDigest"));
    }
    let envelope = result(&f,None); let g = &f["resultGolden"];
    assert_eq!(envelope.result_digest,s(g,"digest")); assert_eq!(envelope.result_id,s(g,"id"));
    assert!(envelope.validates_identity().unwrap());
    assert_eq!(DerivationIdentity::digest("moot.derivation-result.v1",s(g,"canonicalJSON").as_bytes()),s(g,"digest"));
}

#[test]
fn canonical_encoding_distinctions() {
    let a=json!({"text":"路径/a \"q\" \\ end","fields":{"z":2,"a":1},"createdAt":1700000000123i64});
    let b=json!({"createdAt":1700000000123i64,"fields":{"a":1,"z":2},"text":"路径/a \"q\" \\ end"});
    let bytes=DerivationIdentity::canonical_data(&a).unwrap();
    assert_eq!(bytes,r#"{"createdAt":1700000000123,"fields":{"a":1,"z":2},"text":"路径/a \"q\" \\ end"}"#.as_bytes());
    assert_eq!(bytes,DerivationIdentity::canonical_data(&b).unwrap());
    let mut null=a; null["note"]=Value::Null;
    let null=DerivationIdentity::canonical_data(&null).unwrap();
    assert_ne!(null,bytes); assert!(String::from_utf8(null).unwrap().contains("\"note\":null"));
}

#[test]
fn semantic_work_identity() {
    let f=fixture(); let original=work(&f);
    let mut content=original.clone(); content.source_revision.content_digest=DerivationIdentity::content_digest(&(s(&f,"sourceText").to_owned()+" Updated."));
    let mut context=original.clone(); context.source_revision.context_revision.push_str("/new-attribution");
    assert_ne!(content.digest().unwrap(),s(&f,"workDigest")); assert_ne!(context.digest().unwrap(),s(&f,"workDigest"));
    let current=snapshot(&f); let mut lifecycle=current.clone(); lifecycle.eligible=false;
    assert_eq!(current.revision,lifecycle.revision); assert_eq!(lifecycle.revision.digest().unwrap(),s(&f,"sourceDigest"));
    let small=result(&f,None);
    let large=DerivationResult::new(original,"other-device","other-package","other-adapter","large-qualified",DerivationOutcome::CompleteWithResults,
        whole(&f),small.artifact_refs.clone(),small.created_at).unwrap();
    assert_eq!(small.work_key,large.work_key); assert_ne!(small.result_id,large.result_id);
}

#[test]
fn shape_coverage_and_outcome_separation() {
    let f=fixture(); let n=f["sourceByteCount"].as_u64().unwrap() as usize;
    for c in f["coverageCases"].as_array().unwrap() {
        let ranges=|v:&Value|v.as_array().unwrap().iter().map(|r|SourceByteRange::new(r[0].as_i64().unwrap(),r[1].as_i64().unwrap())).collect::<Vec<_>>();
        let covered=c["covered"].as_object().unwrap().iter().map(|(id,rs)|(id.clone(),ranges(rs))).collect();
        let complete=c["complete"].as_bool().unwrap();
        let coverage=DerivationCoverage::new(serde_json::from_value(f["requestedShapeIds"].clone()).unwrap(),covered,ranges(&c["omitted"]),complete,None);
        assert_eq!(coverage.validates(n,if complete {DerivationOutcome::CompleteEmpty}else{DerivationOutcome::Partial}),c["valid"].as_bool().unwrap(),"{}",s(c,"name"));
    }
    let outcomes:Vec<DerivationOutcome>=serde_json::from_value(f["outcomes"].clone()).unwrap();
    assert_eq!(outcomes.iter().map(|x|serde_json::to_string(x).unwrap()).collect::<BTreeSet<_>>().len(),7);
    // A filtered negative is a successful, complete outcome (the source was
    // judged and warrants no facts), so whole coverage validates for it.
    assert!(whole(&f).validates(n,DerivationOutcome::FilteredNegative));
    for outcome in [DerivationOutcome::Partial,DerivationOutcome::Rejected,DerivationOutcome::Failed,DerivationOutcome::Unsupported] {
        assert!(!whole(&f).validates(n,outcome));
    }
    let normalized=DerivationCoverage::new(vec!["employment".into(),"birthday".into(),"birthday".into()],BTreeMap::from([
        ("employment".into(),vec![SourceByteRange::new(0,45)]),("birthday".into(),vec![SourceByteRange::new(20,45),SourceByteRange::new(0,30)])]),vec![],true,None);
    assert_eq!(result(&f,Some(normalized)).result_digest,s(&f["resultGolden"],"digest"));
}

#[test]
fn existing_fact_outcomes_map_to_derivation_outcomes() {
    use FactExtractionOutcome as F;
    use DerivationOutcome as D;
    for (input, expected) in [
        (F::Completed, D::CompleteWithResults),
        (F::CompletedEmpty, D::CompleteEmpty),
        (F::NotApplicable, D::Unsupported),
        (F::Rejected, D::Rejected),
        (F::Pending, D::Partial),
        (F::Partial, D::Partial),
        (F::NeedsSubdivision, D::Partial),
        (F::RetryScheduled, D::Failed),
        (F::BlockedProvider, D::Failed),
    ] {
        assert_eq!(FactDerivationAdapter::outcome(input), expected, "{input:?}");
    }
}

#[test]
fn acceptance_persists_and_duplicates_are_idempotent() {
    // The scratch directory, with the database's -wal / -shm, goes on pass and on panic.
    let scratch=crate::scratch::ScratchDir::new("p03-acceptance");
    let f=fixture(); let path=scratch.join("acceptance.sqlite");
    let config=EstateConfiguration::new(Uuid::new_v4(),BackendConfiguration::Sqlite{path:path.display().to_string(),busy_timeout_secs:5.});
    let storage:Arc<dyn Storage>=Arc::new(SqliteStorage::new(config.clone()).unwrap()); storage.open(&DerivationStore::schema_declaration()).unwrap();
    let store=DerivationStore::new(storage.clone()); let envelope=result(&f,None); let current=snapshot(&f); let policy=policy(&f); let validate=validator(&f);
    store.stage(&envelope).unwrap(); assert_eq!(store.result(&envelope.result_id).unwrap(),Some(envelope.clone()));
    assert_eq!(store.prepare(&envelope.result_id,None,&policy,Some(&validate)).unwrap().disposition,DerivationDisposition::Waiting);
    assert_eq!(store.prepare(&envelope.result_id,Some(&current),&policy,Some(&validate)).unwrap().disposition,DerivationDisposition::Waiting);
    assert!(store.accepted(&envelope.work_key).unwrap().is_none());
    let part=DerivationResultPart::new(&envelope.result_id,s(&f["artifact"],"artifactId"),0,s(&f["artifact"],"text").as_bytes().to_vec());
    assert_eq!(part.digest,s(&f["artifact"],"digest")); store.stage_part(&part).unwrap();
    let ready=store.prepare(&envelope.result_id,Some(&current),&policy,Some(&validate)).unwrap(); assert_eq!(ready.disposition,DerivationDisposition::Ready);
    assert_eq!(commit(&ready,&current,storage.as_ref()),DerivationDisposition::Accepted);
    store.stage(&envelope).unwrap(); store.stage_part(&part).unwrap();
    let duplicate=store.prepare(&envelope.result_id,Some(&current),&policy,Some(&validate)).unwrap();
    assert!(matches!(commit(&duplicate,&current,storage.as_ref()),DerivationDisposition::Accepted|DerivationDisposition::Retained));
    assert_eq!(store.accepted(&envelope.work_key).unwrap().unwrap().result_id,envelope.result_id);
    storage.close().unwrap(); drop(store); drop(storage);
    let reopened:Arc<dyn Storage>=Arc::new(SqliteStorage::new(config).unwrap()); reopened.open(&DerivationStore::schema_declaration()).unwrap();
    let store=DerivationStore::new(reopened.clone()); assert_eq!(store.accepted(&envelope.work_key).unwrap(),Some(envelope.clone()));
    assert_eq!(store.result(&envelope.result_id).unwrap().unwrap().outcome,DerivationOutcome::CompleteWithResults);
    reopened.close().unwrap();
}

#[test]
fn invalid_or_stale_result_never_publishes() {
    let f=fixture(); let storage=backing(); let store=DerivationStore::new(storage.clone()); let envelope=result(&f,None);
    let current=snapshot(&f); let policy=policy(&f); let validate=validator(&f); store.stage(&envelope).unwrap();
    store.stage_part(&DerivationResultPart::new(&envelope.result_id,s(&f["artifact"],"artifactId"),0,b"corrupt".to_vec())).unwrap();
    assert_eq!(store.prepare(&envelope.result_id,Some(&current),&policy,Some(&validate)).unwrap().disposition,DerivationDisposition::Invalid);
    assert!(store.accepted(&envelope.work_key).unwrap().is_none());
    let valid_part=DerivationResultPart::new(&envelope.result_id,s(&f["artifact"],"artifactId"),0,s(&f["artifact"],"text").as_bytes().to_vec());
    assert!(store.stage_part(&valid_part).is_err());
    let storage=backing(); let store=DerivationStore::new(storage.clone()); store.stage(&envelope).unwrap(); store.stage_part(&valid_part).unwrap();
    let mut changed=current.clone(); changed.text="changed".into(); changed.revision.content_digest=DerivationIdentity::content_digest("changed");
    let mut ineligible=current.clone(); ineligible.eligible=false; let mut unauthorized=current.clone(); unauthorized.authorized=false;
    let mut corrupt_source=current.clone(); corrupt_source.text="content digest does not match".into();
    for source in [&changed,&ineligible,&unauthorized,&corrupt_source] {
        let refused=store.prepare(&envelope.result_id,Some(source),&policy,Some(&validate)).unwrap();
        assert_ne!(refused.disposition,DerivationDisposition::Ready); assert!(refused.prepared.is_none()); assert!(store.accepted(&envelope.work_key).unwrap().is_none());
    }
    let ready=store.prepare(&envelope.result_id,Some(&current),&policy,Some(&validate)).unwrap();
    assert_ne!(commit(&ready,&changed,storage.as_ref()),DerivationDisposition::Accepted);
    assert!(store.accepted(&envelope.work_key).unwrap().is_none());
}

#[test]
fn scoped_identity_wire_contract() {
    let node = "55555555-5555-4555-8555-555555555555";
    let wing_scope = ProviderScope::Wing { node_id: node.into() };
    let room_scope = ProviderScope::Room { node_id: node.into() };
    for (kind, scope) in [(ProviderScopeKind::Wing, wing_scope.clone()), (ProviderScopeKind::Room, room_scope.clone())] {
        let value = ScopedModelID::new("lsa-v1", scope.clone());
        assert_eq!(value.raw_value(), format!("lsa-v1/{node}"));
        assert_eq!(ScopedModelID::parse(&value.raw_value(), kind).unwrap(), value);
        assert_eq!(serde_json::from_value::<ProviderScope>(serde_json::to_value(&scope).unwrap()).unwrap(), scope);
    }
    let estate = ScopedModelID::new("random-indexing-v1", ProviderScope::Estate);
    assert_eq!(estate.raw_value(), "random-indexing-v1");
    assert_eq!(ScopedModelID::parse(&estate.raw_value(), ProviderScopeKind::Estate).unwrap(), estate);
    for malformed in ["", "/55555555-5555-4555-8555-555555555555", "lsa-v1/", "lsa-v1/55555555-5555-4555-8555-555555555555/extra", "lsa-v1"] {
        assert!(ScopedModelID::parse(malformed, ProviderScopeKind::Wing).is_err(), "accepted {malformed:?}");
    }
    assert!(ScopedModelID::parse("lsa-v1/55555555-5555-4555-8555-555555555555", ProviderScopeKind::Estate).is_err());

    let space = SignalSpace::new("lsa-v1/55555555-5555-4555-8555-555555555555", "basis-v1", "fp32", 4, "source-bytes-v1");
    let encoded = serde_json::to_value(&space).unwrap();
    let keys: BTreeSet<_> = encoded.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, BTreeSet::from(["modelId", "generation", "representationId", "dimensions", "preparationId"]));
    assert_eq!(serde_json::from_value::<SignalSpace>(encoded).unwrap(), space);
}

#[test]
fn stored_signal_space_uses_only_the_current_covered_generation() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let corpus = CorpusContentEngine::standalone_on(Arc::clone(&storage), vec![EmbeddingModelConfig::RandomIndexing {
        provider: Box::new(RandomIndexingProvider::new()),
    }]).expect("standalone corpus engine");
    let model = "random-indexing-v1";
    assert_eq!(corpus.provider_generations().iter().find(|(id, _)| id == model).unwrap().1, "");
    assert!(corpus.stored_signal_space(model).unwrap().is_none());

    let now = 1_700_000_000i64;
    for (index, text) in [
        "Failed background tasks resume after exponential backoff.",
        "The glossary defines retry policies and delayed jobs without explaining failures.",
        "Gardening notes about tulips and soil.",
    ].into_iter().enumerate() {
        corpus.ingest(text, &format!("p03-space-{index}"), now).unwrap();
    }
    corpus.reindex(now).unwrap();
    let old_space = corpus.stored_signal_space(model).unwrap().expect("covered signal space");
    assert_eq!(old_space.model_id, model);
    assert_eq!(old_space.dimensions, 2048);
    assert_eq!(old_space.representation_id, "fp32");
    assert_eq!(old_space.generation,
        corpus.provider_generations().into_iter().find(|(id, _)| id == model).unwrap().1);
    assert!(!old_space.preparation_id.is_empty());
    let old_generation = corpus.provider_generations().into_iter().find(|(id, _)| id == model).unwrap().1;
    assert!(!old_generation.is_empty());

    CorpusDocumentStore::new(Arc::clone(&storage))
        .put("Retry jobs enter a maritime shipping context with cargo harbors.", "p03-population-change", now + 1)
        .unwrap();
    let trained = corpus.train_trainable_slots(now + 1, true).unwrap();
    let next_generation = trained.get(model).expect("new basis generation");
    assert_ne!(next_generation, &old_generation);
    assert!(corpus.stored_signal_space(model).unwrap().is_none(),
        "a new provider basis cannot describe the previous saved vectors");
    assert!(corpus.backfill_provider_coverage(now + 1, 256).unwrap() > 0);
    let next_space = corpus.stored_signal_space(model).unwrap().expect("new covered signal space");
    assert_eq!(next_space.generation, *next_generation);
    assert_eq!(next_space.dimensions, old_space.dimensions);
    assert_eq!(next_space.preparation_id, old_space.preparation_id);
}
