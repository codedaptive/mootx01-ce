// codechi:test rit
// fact_pass_json_import_tests.rs
//
// The background fact pass the JSON import tail runs below the reindex cap
// (`spawn_fact_vector_pass`), whose thread the coordinator keeps so it can be
// joined. Pinned: a JSON import below the cap ends with its owed facts paid,
// by a pass whose thread is joined here (no sleep), and the pass's rebuild
// span is closed when it ends.
//
// It lives in the integration group because the import reads a seed file it
// writes to a real scratch directory, and the pass runs on a real thread.
// The other fact-pass seams are pinned in src/interface_tools_fact_pass_tests.rs;
// both take their fixtures from tests/support/fact_pass_fixtures.rs.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use aria_mcp::estate_registry::{EstateStorageBackend, OpenEstate};
use aria_mcp::interface_tools::import_json_seed;
use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use genius_locus_kit::{EncodeSpeed, EstateCoordinator};
use uuid::Uuid;

use crate::fact_pass_fixtures::{provision, row_count, spec, vector, NOW};
use crate::scratch::ScratchDir;

/// A deterministic 4-dim encoder, except that the first call carrying
/// `subject` fails: the inline write at filing fails and the fact is left
/// owed, and the import tail's pass (the next such call) pays it.
struct FailOnceEncoder {
    spec: EncoderModelSpec,
    subject: &'static str,
    failed: AtomicBool,
}

impl SpanEncoder for FailOnceEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }
    fn encode_query(&self, text: &str) -> Result<Vec<f32>, EncoderError> {
        Ok(vector(text))
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        if spans.contains(&self.subject) && !self.failed.swap(true, Ordering::SeqCst) {
            return Err(EncoderError::InferenceFailed("first fact encode fails".to_string()));
        }
        Ok(spans.iter().map(|s| vector(s)).collect())
    }
}

#[test]
fn json_import_below_the_cap_ends_with_owed_facts_paid_by_a_joinable_pass() {
    let (mut coord, h, store, vectors) = provision();
    coord.register_span_encoder(
        &h,
        Arc::new(FailOnceEncoder { spec: spec(), subject: "tail subject", failed: AtomicBool::new(false) }),
    );
    let open = OpenEstate {
        coord: Arc::new(Mutex::new(coord)),
        handle: h,
        estate_id: Uuid::from_bytes(h.estate_uuid),
        estate_name: "Fact Pass Estate".to_string(),
        store,
        backend: EstateStorageBackend::InMemory,
    };
    let scratch = ScratchDir::new("fact-pass-seed");
    let seed = scratch.join("seed.json");
    std::fs::write(
        &seed,
        r#"{"format_version": 1, "name": "fact-pass-tail", "records": [
              {"id": "r1", "content": "a record the fact is anchored to", "event_time": "2026-09-01T00:00:00Z", "room": "tail/room"}],
            "facts": [
              {"subject": "tail subject", "predicate": "is owned by", "object": "the beta team", "record_id": "r1"}]}"#,
    )
    .expect("seed");

    let receipt = import_json_seed(&open, &seed, None, EncodeSpeed::Foreground, NOW);
    let receipt = receipt.unwrap_or_else(|_| panic!("import failed"));
    assert_eq!(receipt.facts_written, 1);
    assert!(
        receipt.enqueued_for_encode < EstateCoordinator::reindex_max_jobs_cap(),
        "precondition: the below-cap branch"
    );

    // Join the background pass through the handle the coordinator keeps;
    // `None` means it already finished.
    let thread = open.coord.lock().unwrap().take_fact_vector_pass_thread(&h);
    if let Some(thread) = thread {
        thread.join().expect("fact pass thread");
    }

    // The guard: the inline write failed, so only the tail's pass can have
    // paid the fact. Without it the debt stays 1 and the fact has no rows.
    let guard = open.coord.lock().unwrap();
    assert_eq!(guard.estate_for(&h).unwrap().count_fact_vector_debt().unwrap(), 0);
    let facts = guard.recall_kg_facts(&h).expect("facts");
    let fact = facts.iter().find(|f| f.subject == "tail subject").expect("the seed fact");
    assert_eq!(row_count(&vectors, &fact.id), 2);
    assert!(!guard.derived_rebuild_active(&h), "the pass closed its rebuild span");
    assert!(guard.take_fact_vector_pass_thread(&h).is_none(), "the finished pass dropped its entry");
}
