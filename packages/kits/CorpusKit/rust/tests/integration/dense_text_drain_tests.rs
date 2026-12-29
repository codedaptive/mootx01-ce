//! The content queue drain embeds the record's dense text, not its keyword supplement, and writes
//! the same vectors as per-record indexing. These drain the real ingest queue, so they are integration.

use crate::dense_text::{open, record, MODEL, NOW};
use corpus_kit::{content_digest, ContentIndexJob, CorpusContentChange, CorpusContentEngine};
use std::sync::Arc;

fn drain(engine: &Arc<CorpusContentEngine>, id: &str) {
    engine.mount_ingest_queue().expect("mount content queue");
    let change = CorpusContentChange::Upsert {
        id: id.to_string(), revision: 1, digest: content_digest("plain words"),
    };
    engine.enqueue_change_batch(&[(ContentIndexJob::from_change(&change, None), NOW)]).expect("enqueue");
    engine.await_ingest_drain().expect("drain");
    engine.drop_ingest_queue();
}

#[test]
fn queue_drain_embeds_verbatim_text_not_facts() {
    let (engine, seen) = open(vec![record("a", None)]);
    drain(&engine, "a");
    assert_eq!(&*seen.lock().unwrap(), &["plain words"]);
}

#[test]
fn per_record_and_drain_write_the_same_vectors() {
    let (engine, _) = open(vec![record("a", None), record("b", None)]);
    assert!(engine.index_content("a", NOW).unwrap());
    drain(&engine, "b");
    let (_, vectors, _) = engine.scoped_lsa_resources();
    for lane in [0, 1] {
        let a = vectors.get_payload("a", lane, MODEL).unwrap().expect("per-record vector");
        let b = vectors.get_payload("b", lane, MODEL).unwrap().expect("drained vector");
        assert_eq!(a.kind, b.kind, "lane {lane}");
        assert_eq!(a.dim, b.dim, "lane {lane}");
        assert_eq!(a.scale.map(f32::to_bits), b.scale.map(f32::to_bits), "lane {lane}");
        assert_eq!(a.bytes, b.bytes, "lane {lane}");
    }
}
