// codechi:test zit
//! Liveness: encoder activation clears bit 14 only on living facts.

use std::sync::Arc;
use locus_kit::encoder_model_store::EncoderModelRow;
use locus_kit::encoder_model_store::EncoderModelStore;
use locus_kit::encoder_model_store::Pooling;
use locus_kit::kg_fact::KGFact;

use super::support::*;

// --- Encoder activation's clear of bit 14 ------------------------------------

/// A registry row for the liveness encoder fixture. Copied from the encoder registry tests.
fn sp4_encoder_spec(model_id: &str) -> EncoderModelRow {
    EncoderModelRow {
        model_id: model_id.to_string(),
        model_version: "r1".to_string(),
        dim: 384,
        query_prefix: String::new(),
        doc_prefix: String::new(),
        pooling: Pooling::Mean,
        tokenizer_hash: "sha256-of-vocab".to_string(),
        window_words: 60,
        overlap_divisor: 2,
        max_spans: 32,
        max_sequence: 256,
        state_bitmap: 0,
    }
}

/// Encoder activation. Activation clears bit 14 on living facts and leaves
/// it on retired ones. Each fact below carries bit 14, so after activation it must
/// still carry bit 14 exactly when its raw is outside Cluster A.
#[test]
fn sp4_v4_activation_clears_bit14_only_on_cluster_a_facts() {
    let (_store, estate, storage) = in_memory_estate("sp4-v4");
    let (_source, seeded) = sp4_seed_state_facts(&estate, storage.as_ref(), "v4");
    for id in seeded.keys() {
        write_bitmap(storage.as_ref(), "kg_facts", id, "operationalBitmap", KGFact::FACT_VECTORS_INDEXED_FLAG);
    }
    let registry = EncoderModelStore::new(Arc::clone(&storage));
    registry.upsert(&sp4_encoder_spec("sp4-encoder-w60")).expect("upsert encoder");
    registry.activate("sp4-encoder-w60").expect("activate encoder");
    let mut mismatches = Vec::new();
    for (id, raw) in &seeded {
        let operational = stored_bitmap(storage.as_ref(), "kg_facts", id, "operationalBitmap");
        let kept = operational & KGFact::FACT_VECTORS_INDEXED_FLAG != 0;
        let expected = !SP4_LIVING_RAWS.contains(raw);
        if kept != expected {
            mismatches.push(format!("activate: fact at raw {raw} keeps bit 14 = {kept}, ruling expects {expected}"));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
