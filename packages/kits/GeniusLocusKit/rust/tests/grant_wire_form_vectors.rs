// codechi:test rit
// Grant wire-form vectors, read from the shared
// `Tests/Conformance/grant_wire_form_vectors.json`.
//
// Both ports write exactly the vector bytes for every scope and lifetime, read
// them back to the same value, and refuse the pre-1.17 forms with the shared
// fix-it (the upgrade fix-it below format 1.17, the re-issue fix-it naming the
// grant from 1.17) and every other non-form as corrupt. The 1.16 → 1.17 hop
// that converts the legacy forms is tested in
// `rust/schema-migrations/tests/grant_wire_form_migration_tests.rs`.

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::{
    legacy_wire_form_fix_it, unconverted_wire_form_fix_it, CustodyMode, Grant, GrantLifetime, GrantScope, GrantStore, GrantStoreError,
    ReSharePermission,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, TypedValue};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

fn vectors() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Tests/Conformance/grant_wire_form_vectors.json");
    let text = std::fs::read_to_string(&path).expect("grant wire-form vectors are readable");
    serde_json::from_str(&text).expect("grant wire-form vectors are valid JSON")
}

fn str_field<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_else(|| panic!("vector field {key} is a string: {v}"))
}

fn scope(v: &Value) -> GrantScope {
    let value = || str_field(v, "value").to_string();
    match str_field(v, "case") {
        "wholeEstate" => GrantScope::WholeEstate,
        "wing" => GrantScope::Wing(value()),
        "room" => GrantScope::Room(value()),
        "latticeSubtree" => GrantScope::LatticeSubtree { udc_code: value() },
        "singleRow" => GrantScope::SingleRow(Uuid::parse_str(&value()).expect("vector uuid")),
        other => panic!("unknown scope case {other}"),
    }
}

fn lifetime(v: &Value) -> GrantLifetime {
    match str_field(v, "case") {
        "permanent" => GrantLifetime::Permanent,
        // The grant store's own conversion: epoch milliseconds / 1000.
        "until" => GrantLifetime::Until(v["deadline_epoch_ms"].as_i64().expect("deadline ms") as f64 / 1000.0),
        "decayWindow" => GrantLifetime::DecayWindow { seconds: v["seconds"].as_i64().expect("seconds") },
        other => panic!("unknown lifetime case {other}"),
    }
}

/// Read `json` as `column` through the grant store's public text-row decode.
fn read_column(column: &str, json: &str) -> Result<(GrantScope, GrantLifetime), GrantStoreError> {
    let id = Uuid::new_v4().to_string();
    let grantee = Uuid::new_v4().to_string();
    let mut row: HashMap<&str, &str> = HashMap::from([
        ("id", id.as_str()),
        ("grantee_id", grantee.as_str()),
        ("issued_at", "2026-06-01T00:00:00.000Z"),
        ("scope_json", r#"{"type":"wholeEstate"}"#),
        ("lifetime_json", r#"{"type":"permanent"}"#),
    ]);
    row.insert(column, json);
    GrantStore::decode_row(&row).map(|stored| (stored.grant.scope, stored.grant.lifetime))
}

#[test]
fn grant_wire_form_vectors_name_the_wire_form_format() {
    // 1.17 is the format that fixed the wire form; later formats keep it.
    assert_eq!(str_field(&vectors(), "format_version"), EstateFormatVersion::V1_17.to_string());
    assert!(EstateFormatVersion::CURRENT >= EstateFormatVersion::V1_17);
}

#[test]
fn grant_wire_form_every_scope_writes_the_vector_bytes_and_reads_them_back() {
    for v in vectors()["scopes"].as_array().expect("scopes") {
        let scope = scope(v);
        assert_eq!(serde_json::to_string(&scope).unwrap(), str_field(v, "json"), "{v}");
        assert_eq!(read_column("scope_json", str_field(v, "json")).expect("reads").0, scope, "{v}");
    }
}

#[test]
fn grant_wire_form_every_lifetime_writes_the_vector_bytes_reads_them_back_and_keeps_its_token() {
    for v in vectors()["lifetimes"].as_array().expect("lifetimes") {
        let lifetime = lifetime(v);
        assert_eq!(serde_json::to_string(&lifetime).unwrap(), str_field(v, "json"), "{v}");
        let read = read_column("lifetime_json", str_field(v, "json")).expect("reads").1;
        assert_eq!(read, lifetime, "{v}");
        assert_eq!(read.signing_token(), str_field(v, "signing_token"), "{v}");
    }
}

#[test]
fn grant_wire_form_a_deadline_between_milliseconds_is_written_at_the_stored_millisecond() {
    let deadline = 1_780_272_100.123_456_7;
    let json = serde_json::to_string(&GrantLifetime::Until(deadline)).unwrap();
    assert_eq!(json, r#"{"type":"until","deadline":"2026-06-01T00:01:40.123Z"}"#);
    assert_eq!(read_column("lifetime_json", &json).unwrap().1, GrantLifetime::Until(Grant::stored_instant(deadline)));
}

#[test]
fn grant_wire_form_every_pre_1_17_form_is_refused_with_the_fix_it_naming_mootx01_upgrade() {
    let vectors = vectors();
    for v in vectors["legacy"].as_array().expect("legacy") {
        let column = str_field(v, "column");
        let fix_it = str_field(&vectors["fix_it"], column);
        assert_eq!(legacy_wire_form_fix_it(column), fix_it);
        assert!(fix_it.contains("`mootx01 upgrade`"));
        assert_eq!(
            read_column(column, str_field(v, "json")).map(|_| ()),
            Err(GrantStoreError::LegacyWireForm { column: column.to_string(), fix_it: fix_it.to_string() }),
            "{v}"
        );
    }
}

#[test]
fn grant_wire_form_every_non_form_is_refused_as_corrupt_not_as_legacy() {
    for v in vectors()["refused"].as_array().expect("refused") {
        let result = read_column(str_field(v, "column"), str_field(v, "json"));
        assert!(matches!(result, Err(GrantStoreError::CorruptRow(_))), "{v}: {result:?}");
    }
}

fn grant(scope: GrantScope, lifetime: GrantLifetime) -> Grant {
    Grant {
        id: Uuid::new_v4(),
        grantee_estate_id: Uuid::new_v4(),
        scope,
        content_level: 2,
        lifetime,
        custody_mode: CustodyMode::Mediated,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 1.0,
        issued_at: 1_780_272_000.0,
        signature: vec![1, 2, 3],
    }
}

fn raw_column(storage: &dyn Storage, id: Uuid, column: &str) -> Option<TypedValue> {
    let predicate = locus_kit::id_binding::id_eq(Column::new("grants", "id"), &id);
    storage.row_store().query("grants", Some(&predicate), &[], None, None).unwrap()
        .into_iter().next().and_then(|row| row.values.get(column).cloned())
}

#[test]
fn grant_wire_form_the_store_writes_the_vector_bytes_and_reads_the_grant_back_unchanged() {
    let vectors = vectors();
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = GrantStore::new(Arc::clone(&storage)).expect("grant store");
    let scopes = vectors["scopes"].as_array().unwrap();
    let lifetimes = vectors["lifetimes"].as_array().unwrap();
    for (s, l) in scopes.iter().zip(lifetimes.iter().cycle()) {
        let grant = grant(scope(s), lifetime(l));
        store.insert(&grant).expect("insert");
        assert_eq!(raw_column(storage.as_ref(), grant.id, "scope_json"), Some(TypedValue::Text(str_field(s, "json").into())));
        assert_eq!(raw_column(storage.as_ref(), grant.id, "lifetime_json"), Some(TypedValue::Text(str_field(l, "json").into())));
        let read = store.get(grant.id).expect("get").expect("present").grant;
        assert_eq!(read, grant);
        assert_eq!(read.signing_payload(), grant.signing_payload(), "the signed bytes survive the round trip");
    }
}

#[test]
fn grant_wire_form_a_stored_grant_in_a_pre_1_17_form_is_refused_at_read_with_the_fix_it() {
    let vectors = vectors();
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = GrantStore::new(Arc::clone(&storage)).expect("grant store");
    for v in vectors["legacy"].as_array().unwrap() {
        let column = str_field(v, "column");
        let grant = grant(GrantScope::WholeEstate, GrantLifetime::Permanent);
        store.insert(&grant).expect("insert");
        let predicate = locus_kit::id_binding::id_eq(Column::new("grants", "id"), &grant.id);
        storage.row_store().update("grants",
            std::collections::BTreeMap::from([(column.to_string(), TypedValue::Text(str_field(v, "json").into()))]),
            &predicate).unwrap();
        let expected = GrantStoreError::LegacyWireForm { column: column.to_string(), fix_it: legacy_wire_form_fix_it(column) };
        assert_eq!(store.get(grant.id).map(|_| ()), Err(expected.clone()), "{v}");
        assert_eq!(store.active_grants().map(|_| ()), Err(expected), "{v}");
        storage.row_store().delete("grants", &predicate).unwrap();
    }
}

#[test]
fn grant_wire_form_the_unconverted_fix_it_is_the_vector_text() {
    let pinned = &vectors()["unconverted_fix_it"];
    let id = Uuid::parse_str(str_field(pinned, "id")).expect("vector uuid");
    for column in ["scope_json", "lifetime_json"] {
        let fix_it = unconverted_wire_form_fix_it(&id, column);
        assert_eq!(fix_it, str_field(pinned, column));
        assert!(fix_it.contains(&id.to_string()) && fix_it.contains("re-issue"), "{fix_it}");
        assert!(!fix_it.contains("run `mootx01 upgrade`"), "{fix_it}");
    }
}

/// Every legacy vector stored as one grant's `column` on an estate stamped at
/// `stamp`, and the refusals the store's `get`, `active_grants` and `active`
/// return for it.
fn refusals_on_an_estate_at(stamp: EstateFormatVersion) -> Vec<(Uuid, String, [GrantStoreError; 3])> {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = GrantStore::new(Arc::clone(&storage)).expect("grant store");
    EstateFormatStore::new(Arc::clone(&storage)).stamp(stamp, 1_780_272_000_000).expect("stamp");
    let mut out = Vec::new();
    for v in vectors()["legacy"].as_array().unwrap() {
        let column = str_field(v, "column");
        let grant = grant(GrantScope::WholeEstate, GrantLifetime::Permanent);
        store.insert(&grant).expect("insert");
        let predicate = locus_kit::id_binding::id_eq(Column::new("grants", "id"), &grant.id);
        storage.row_store().update("grants",
            std::collections::BTreeMap::from([(column.to_string(), TypedValue::Text(str_field(v, "json").into()))]),
            &predicate).unwrap();
        let refused = [
            store.get(grant.id).map(|_| ()).expect_err("get refuses"),
            store.active_grants().map(|_| ()).expect_err("active_grants refuses"),
            store.active(1_780_272_000.0).map(|_| ()).expect_err("active refuses"),
        ];
        out.push((grant.id, column.to_string(), refused));
        storage.row_store().delete("grants", &predicate).unwrap();
    }
    out
}

#[test]
fn grant_wire_form_a_pre_1_17_form_on_a_1_17_estate_is_refused_with_the_re_issue_fix_it() {
    let later = EstateFormatVersion { major: 1, minor: 18 };
    for stamp in [EstateFormatVersion::V1_17, later] {
        let refusals = refusals_on_an_estate_at(stamp);
        assert!(!refusals.is_empty());
        for (id, column, refused) in refusals {
            let expected = GrantStoreError::UnconvertedWireForm {
                id, column: column.clone(), fix_it: unconverted_wire_form_fix_it(&id, &column) };
            assert_eq!(refused, [expected.clone(), expected.clone(), expected], "{stamp} {column}");
        }
    }
}

#[test]
fn grant_wire_form_a_pre_1_17_form_on_a_1_16_estate_keeps_the_upgrade_fix_it() {
    let refusals = refusals_on_an_estate_at(EstateFormatVersion::V1_16);
    assert!(!refusals.is_empty());
    for (_, column, refused) in refusals {
        let expected = GrantStoreError::LegacyWireForm { column: column.clone(), fix_it: legacy_wire_form_fix_it(&column) };
        assert_eq!(refused, [expected.clone(), expected.clone(), expected], "{column}");
    }
}

/// Every legacy vector stored as one grant's `column` on an estate stamped at
/// `stamp`, then debited by `debit_budget`: the refusal it returns and the
/// `inference_budget` the row holds after the call.
fn debits_on_an_estate_at(stamp: EstateFormatVersion) -> Vec<(Uuid, String, GrantStoreError, Option<TypedValue>)> {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = GrantStore::new(Arc::clone(&storage)).expect("grant store");
    EstateFormatStore::new(Arc::clone(&storage)).stamp(stamp, 1_780_272_000_000).expect("stamp");
    let mut out = Vec::new();
    for v in vectors()["legacy"].as_array().unwrap() {
        let column = str_field(v, "column");
        let grant = grant(GrantScope::WholeEstate, GrantLifetime::Permanent);
        store.insert(&grant).expect("insert");
        let predicate = locus_kit::id_binding::id_eq(Column::new("grants", "id"), &grant.id);
        storage.row_store().update("grants",
            std::collections::BTreeMap::from([(column.to_string(), TypedValue::Text(str_field(v, "json").into()))]),
            &predicate).unwrap();
        let refused = store.debit_budget(grant.id, 0.25).expect_err("debit_budget refuses");
        out.push((grant.id, column.to_string(), refused, raw_column(storage.as_ref(), grant.id, "inference_budget")));
        storage.row_store().delete("grants", &predicate).unwrap();
    }
    out
}

#[test]
fn grant_wire_form_debit_budget_on_a_pre_1_17_form_on_a_1_17_estate_is_refused_with_the_re_issue_fix_it_and_debits_nothing() {
    let debits = debits_on_an_estate_at(EstateFormatVersion::V1_17);
    assert!(!debits.is_empty());
    for (id, column, refused, budget) in debits {
        let expected = GrantStoreError::UnconvertedWireForm {
            id, column: column.clone(), fix_it: unconverted_wire_form_fix_it(&id, &column) };
        assert_eq!(refused, expected, "{column}");
        assert_eq!(budget, Some(TypedValue::Float(1.0)), "{column}: the refused debit leaves the budget unchanged");
    }
}

#[test]
fn grant_wire_form_debit_budget_on_a_pre_1_17_form_on_a_1_16_estate_keeps_the_upgrade_fix_it_and_debits_nothing() {
    let debits = debits_on_an_estate_at(EstateFormatVersion::V1_16);
    assert!(!debits.is_empty());
    for (_, column, refused, budget) in debits {
        let expected = GrantStoreError::LegacyWireForm { column: column.clone(), fix_it: legacy_wire_form_fix_it(&column) };
        assert_eq!(refused, expected, "{column}");
        assert_eq!(budget, Some(TypedValue::Float(1.0)), "{column}: the refused debit leaves the budget unchanged");
    }
}
