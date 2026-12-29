// codechi:test rit
//! A refused inbound record writes one log line naming its table and key,
//! with no values. The lines are also kept on the
//! pulling thread so the test can read them.
use super::*;

mod support;
use support::*;
pub(super) use support::LINES;

#[test]
fn each_refused_record_logs_its_table_and_key_and_no_value() {
    let relay = Arc::new(FederationRelay::new());
    let mut a = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut b = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    a.enable(manifest("test-kit"), storage()).unwrap();
    b.enable(manifest("other-kit"), storage()).unwrap();
    let family = crate::pairing::HyperplaneFamilySpec::new(42);
    a.pair(&b, family.clone()).unwrap();
    b.pair(&a, family).unwrap();
    let secret = "peer-secret-value";
    let keys = [Uuid::new_v4(), Uuid::new_v4()];
    for key in keys {
        let values = SyncValueMap::from_typed(BTreeMap::from([
            ("id".to_string(), TypedValue::Uuid(key)), ("content".to_string(), TypedValue::Text(secret.into()))]));
        a.enqueue(SyncRecord::new("drawers", SyncEventKind::Insert, key, Some(values),
            substrate_types::hlc::HLC { physical_time: 1, logical_count: 0, node_id: 1 }, 1, "test-kit")).unwrap();
    }
    a.push().unwrap();
    LINES.with(|lines| lines.borrow_mut().clear());
    let receipt = b.pull().unwrap();
    assert_eq!(receipt.conflicts, 2, "both records refused (kit mismatch)");
    let lines = LINES.with(|lines| lines.borrow().clone());
    assert_eq!(lines.len(), 2, "one line per refused record: {lines:?}");
    // The outbox orders by HLC only and both records share one, so each
    // key is looked up rather than paired by position.
    for key in keys {
        let line = lines.iter().find(|line| line.contains(&key.to_string()))
            .unwrap_or_else(|| panic!("a line names {key}: {lines:?}"));
        assert!(line.contains("table=drawers"), "{line}");
        assert!(!line.contains(secret), "no value is logged: {line}");
    }
}

/// A table name the manifest does not declare came from the peer: it is
/// written as its length only, so a newline in it cannot forge a line.
#[test]
fn an_undeclared_table_name_is_never_written_as_sent() {
    let relay = Arc::new(FederationRelay::new());
    let mut a = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut b = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    a.enable(manifest("test-kit"), storage()).unwrap();
    b.enable(manifest("test-kit"), storage()).unwrap();
    let family = crate::pairing::HyperplaneFamilySpec::new(42);
    a.pair(&b, family.clone()).unwrap();
    b.pair(&a, family).unwrap();
    // A combining sequence counts as its Unicode scalars.
    let forged = "drawers\nrefused inbound record: table=kg_facts e\u{301}\u{1F600}";
    a.enqueue(SyncRecord::new(forged, SyncEventKind::Insert, Uuid::new_v4(), None,
        substrate_types::hlc::HLC { physical_time: 1, logical_count: 0, node_id: 1 }, 1, "test-kit")).unwrap();
    a.push().unwrap();
    LINES.with(|lines| lines.borrow_mut().clear());
    assert_eq!(b.pull().unwrap().conflicts, 1);
    let lines = LINES.with(|lines| lines.borrow().clone());
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(!lines[0].contains('\n') && !lines[0].contains("kg_facts"), "{}", lines[0]);
    assert!(lines[0].contains(&format!("table=<unknown len={}>", forged.chars().count())), "{}", lines[0]);
}
