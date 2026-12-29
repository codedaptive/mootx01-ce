// codechi:test rit
use std::{collections::BTreeMap, sync::Arc};

use genius_locus_kit::derivations::{DerivationIdentity, DerivationStore, SourceRevision, WorkKey};
use genius_locus_kit::glk_fact_derivation_acceptance_source::GlkFactDerivationAcceptanceSource;
use locus_kit::error::LocusKitError;
use locus_kit::fact_derivation_acceptance_source::{FactDerivationAcceptancePointer, FactDerivationAcceptanceSource};
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::{Storage, TypedValue};
use uuid::Uuid;

#[test]
fn carries_binding_protocol_by_estate_format() {
    let mut failures = Vec::new();
    for (name, kit, format, expected) in [
        ("no ledger", None, None, Ok(false)),
        ("1.10", Some("GLKEstateFormat"), Some((1, TypedValue::Int(10))), Ok(false)),
        ("1.11", Some("GLKEstateFormat"), Some((1, TypedValue::Int(11))), Ok(true)),
        ("2.0", Some("GLKEstateFormat"), Some((2, TypedValue::Int(0))), Ok(true)),
        ("missing row", Some("GLKEstateFormat"), None, Err(LocusKitError::InvalidContent("registered estate format missing".into()))),
        ("malformed minor", Some("GLKEstateFormat"), Some((1, TypedValue::Text("11".into()))), Err(LocusKitError::InvalidContent("registered estate format malformed".into()))),
        ("unregistered readable 1.11", Some("OtherKit"), Some((1, TypedValue::Int(11))), Ok(false)),
    ] {
        let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
        if let Some(kit) = kit {
            storage.open(&SchemaDeclaration::new(kit, 1, vec![TableDeclaration::new(
                "glk_estate_format", vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("major"), ColumnDeclaration::int("minor")], vec!["id".into()],
            )])).unwrap();
        }
        if let Some((major, minor)) = format {
            storage.row_store().insert("glk_estate_format", BTreeMap::from([
                ("id".into(), TypedValue::Text("estate-format".into())),
                ("major".into(), TypedValue::Int(major)),
                ("minor".into(), minor),
            ])).unwrap();
        }
        let source = GlkFactDerivationAcceptanceSource::new(Arc::clone(&storage));
        for (probe, actual) in [
            ("format", source.carries_binding_protocol_by_estate_format()),
            ("source probe", FactDerivationBindingStore::has_protocol_schema_with_acceptance_source(storage.as_ref(), Some(&source))),
            ("direct probe", FactDerivationBindingStore::has_protocol_schema(storage.as_ref())),
        ] {
            if actual != expected {
                failures.push(format!("{name}: {probe}: expected {expected:?}, got {actual:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn acceptance_pointer_storage_fault_keeps_error() {
    use persistence_kit::test_support::{FaultCell, FaultingStorage};
    use persistence_kit::StorageError;
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    inner.open(&DerivationStore::schema_declaration()).unwrap();
    let cell = FaultCell::for_table("derivation_acceptance");
    let storage: Arc<dyn Storage> = Arc::new(FaultingStorage::new(inner, cell.clone()));
    cell.arm(StorageError::BackendUnavailable { reason: "injected".into() });
    let source = GlkFactDerivationAcceptanceSource::new(storage);
    assert_eq!(source.acceptance_pointer("work"), Err(LocusKitError::Storage(
        StorageError::BackendUnavailable { reason: "injected".into() }
    )));
}

#[test]
fn acceptance_pointer() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../Tests/Fixtures/adr032033/P03-identity-acceptance.json")).unwrap();
    let revision: SourceRevision = serde_json::from_value(fixture["sourceRevision"].clone()).unwrap();
    let fields = &fixture["workFields"];
    let work = WorkKey::new(revision, fields["taskId"].as_str().unwrap(), fields["semanticRecipeId"].as_str().unwrap(), fields["catalogId"].as_str().unwrap(), fields["targetPolicyRevision"].as_str().unwrap());
    let digest = work.digest().unwrap();
    let id = DerivationIdentity::result_id(&DerivationIdentity::digest("moot.derivation-acceptance.v1", digest.as_bytes())).unwrap();
    for (id, key, result, revision) in [
        ("current-id", "current-work", "current-result", "current-revision"),
        (id.as_str(), digest.as_str(), "dangling-result", "stale-revision"),
    ] {
        storage.row_store().insert("derivation_acceptance", BTreeMap::from([
            ("id".into(), TypedValue::Text(id.into())),
            ("work_key_digest".into(), TypedValue::Text(key.into())),
            ("result_id".into(), TypedValue::Text(result.into())),
            ("result_digest".into(), TypedValue::Text("unmatched-digest".into())),
            ("source_revision_digest".into(), TypedValue::Text(revision.into())),
            ("quality_rank".into(), TypedValue::Int(1)),
            ("outcome".into(), TypedValue::Text("completeWithResults".into())),
        ])).unwrap();
    }
    let source = GlkFactDerivationAcceptanceSource::new(Arc::clone(&storage));
    let mut failures = Vec::new();
    let quality = DerivationStore::new(Arc::clone(&storage)).accepted_with_quality_rank(&work);
    if !matches!(quality, Ok(None) | Err(_)) {
        failures.push(format!("dangling: quality reader returned {quality:?}"));
    }
    for (name, key, expected) in [
        ("current", "current-work", Some(FactDerivationAcceptancePointer { result_id: "current-result".into(), source_revision_digest: "current-revision".into() })),
        ("missing", "missing-work", None),
        ("dangling", digest.as_str(), Some(FactDerivationAcceptancePointer { result_id: "dangling-result".into(), source_revision_digest: "stale-revision".into() })),
    ] {
        let actual = source.acceptance_pointer(key);
        if actual.as_ref().ok() != Some(&expected) {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
