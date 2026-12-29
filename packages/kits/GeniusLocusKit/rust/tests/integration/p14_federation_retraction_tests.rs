//! P14 federation retraction. After each source change the test waits, with no
//! deadline, for the sync engine's observer thread to queue every retraction in
//! `_fed_outbox` before it pushes. A real miss hangs; the runner's hang watch ends
//! the run, after the stderr line names the tables still short. The test is in the
//! integration group because it waits on a real background thread.
use std::{collections::{BTreeMap, BTreeSet}, io::Write, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::{Duration, SystemTime, UNIX_EPOCH}};

use convergence_kit::{SyncEngine, SyncEventKind, SyncRecord};
use genius_locus_kit::{derivation_sync_storage::DerivationSyncStorage,
    derivations::{DerivationDisposition, DerivationStore}};
use persistence_kit::TypedValue;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::p14_derivation_sync_support::*;

#[test]
fn federation_applies_source_retractions_and_preserves_the_senders_restricted_local_artifacts() {
    for change in ["restricted", "secret", "revoked"] {
        let (mut a, mut b, source_id, result_id, policies) = produced();
        let granted = Arc::new(AtomicBool::new(true));
        let access = granted.clone();
        a.engine.disable().unwrap();
        a.sync_storage = Arc::new(DerivationSyncStorage::with_source_access(a.storage.clone(),
            Arc::new(move |_, _| Ok(access.load(Ordering::SeqCst)))));
        let configured = peer_manifest(&a);
        a.engine.enable(configured, a.sync_storage.clone()).unwrap();
        let mut sequence = 0;
        send_all(&mut a, &mut b, &mut sequence);
        assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies,NOW).unwrap(),
            DerivationDisposition::Accepted);
        assert_eq!(visible(&b, &source_id).len(), 1);
        let families = ["derivation_results", "derivation_result_parts", "kg_facts",
            "fact_derivation_bindings", "kg_fact_canonical_values"];
        let originals: BTreeMap<_, _> = families.iter().map(|table|
            (*table, rows(&a, table).into_iter().map(|row| row.values).collect::<Vec<_>>())).collect();
        for table in families {
            assert!(!rows(&b, table).is_empty(), "{change}: peer initially has {table}");
        }
        let mut source = rows(&a, "drawers").into_iter().find(|row|
            row.get("id") == Some(&TypedValue::Text(source_id.clone()))).unwrap();
        if change == "revoked" { granted.store(false, Ordering::SeqCst); }
        else {
            let prior = match source.get("adjectiveBitmap") {
                Some(TypedValue::Bitmap(value) | TypedValue::Int(value)) => *value,
                other => panic!("missing source sensitivity: {other:?}"),
            };
            let tier = if change == "restricted" { 32 } else { 48 };
            source.values.insert("adjectiveBitmap".into(), TypedValue::Bitmap((prior & !(63 << 6)) | (tier << 6)));
        }
        // A real local source update drives the production observer's retraction fan-out.
        // The unchanged source write in the revoked case announces the changed access decision.
        a.storage.row_store().upsert("drawers", source.values.clone(), &["id".into()]).unwrap();
        let expected_tables: BTreeSet<_> = families.into_iter().chain(["drawers"]).collect();
        // Wait for one retraction per row, not one per table: a family can hold
        // two rows (derivation_results), and each needs its own retraction
        // queued before the push.
        let expected_rows: BTreeMap<&str, usize> = originals.iter().map(|(table, rows)| (*table, rows.len()))
            .chain([("drawers", 1)]).collect();
        // Poll with no deadline. The 50 ms sleep keeps a real miss nearly idle, so the
        // runner's hang watch (silence and low CPU) can end it. The shortfall goes straight to stderr, which
        // libtest does not capture, once at first and again each time it changes.
        let mut reported: Option<BTreeMap<&str, (usize, usize)>> = None;
        loop {
            let mut queued: BTreeMap<String, usize> = BTreeMap::new();
            for row in rows(&a, "_fed_outbox") {
                if let Some(TypedValue::Text(table)) = row.get("table_name") { *queued.entry(table.clone()).or_default() += 1; }
            }
            let short: BTreeMap<&str, (usize, usize)> = expected_rows.iter()
                .map(|(table, need)| (*table, (queued.get(*table).copied().unwrap_or(0), *need)))
                .filter(|(_, (have, need))| have < need).collect();
            if short.is_empty() { break; }
            if reported.as_ref() != Some(&short) {
                writeln!(std::io::stderr(), "{change}: waiting for observer retractions; short (have/need): {}",
                    short.iter().map(|(table, (have, need))| format!("{table} {have}/{need}")).collect::<Vec<_>>().join(", ")).unwrap();
                reported = Some(short);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let sent = a.engine.push().unwrap();
        assert!(sent.pushed >= expected_tables.len(), "{change}: source and every artifact family travel");
        let received = b.engine.pull().unwrap();
        assert_eq!(received.pulled, sent.pushed, "{change}: all tombstones apply through Federation");
        assert_eq!(received.conflicts, 0);
        assert!(rows(&b, "drawers").iter().all(|row| row.get("id") != Some(&TypedValue::Text(source_id.clone()))),
            "{change}: peer no longer retains the source body");
        for table in families {
            assert!(rows(&b, table).is_empty(), "{change}: peer must remove {table} bodies and metadata");
        }
        assert!(visible(&b, &source_id).is_empty());
        assert!(DerivationStore::new(b.storage.clone()).result(&result_id).unwrap().is_none());
        // A peer may repeat a retraction. Applying those real inbound tombstones must
        // preserve A's now-private source-bound artifacts instead of deleting its local history.
        let millis = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64 + 1_000;
        let mut repeated = 0;
        for (table, values) in &originals {
            let key = if *table == "kg_fact_canonical_values" { "fact_id" } else { "id" };
            for row in values {
                let id = match row.get(key).unwrap() {
                    TypedValue::Text(id) => Uuid::parse_str(id).unwrap(),
                    TypedValue::Uuid(id) => *id,
                    other => panic!("invalid artifact identity: {other:?}"),
                };
                repeated += 1;
                b.engine.enqueue(SyncRecord::new(*table, SyncEventKind::Delete, id, None,
                    HLC { physical_time: millis, logical_count: repeated as i32, node_id: 15 },
                    manifest().schema_version, KIT)).unwrap();
            }
        }
        let sent_back = b.engine.push().unwrap();
        assert!(sent_back.pushed >= repeated);
        let reapplied = a.engine.pull().unwrap();
        assert_eq!(reapplied.pulled, sent_back.pushed);
        assert_eq!(reapplied.conflicts, 0);
        for (table, original) in originals {
            assert_eq!(rows(&a, table).into_iter().map(|row| row.values).collect::<Vec<_>>(), original,
                "{change}: sender preserves exact local {table} bytes after inbound retraction");
        }
        assert_eq!(rows(&a, "drawers").into_iter().find(|row|
            row.get("id") == Some(&TypedValue::Text(source_id.clone()))).unwrap().values, source.values);
        assert_eq!(a.extractor.calls.load(Ordering::SeqCst), 1);
        assert_eq!(b.extractor.calls.load(Ordering::SeqCst), 0);
    }
}
