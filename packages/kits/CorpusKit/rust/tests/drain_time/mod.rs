//! The drain-timestamp tests' instants, texts and canonical-record helpers, shared by the
//! unit program's `drain_timestamp_parity_tests` and the integration program's
//! `drain_clock_on_encoded_tests`. Instants match Tests/CorpusKitTestSupport/DrainTime.swift;
//! the texts are not shared (Swift's differ).

use corpus_kit::{
    content_digest, ContentIndexJob, CorpusContentChange, CorpusContentStore, CorpusDocumentStore,
};
use persistence_kit::Storage;
use std::sync::Arc;

pub const FIRST: i64 = 1_000_000;
pub const BATCH: i64 = 3_000_000;
pub const TEXT_A: &str = "harbour ferry and tide";
pub const TEXT_C: &str = "signal bridge over the meadow";

pub fn put(storage: &Arc<dyn Storage>, id: &str, text: &str, filed_at: i64) {
    CorpusContentStore::put(&CorpusDocumentStore::new(Arc::clone(storage)), text, id, filed_at)
        .expect("put canonical record");
}

pub fn upsert(id: &str, text: &str) -> ContentIndexJob {
    ContentIndexJob::from_change(
        &CorpusContentChange::Upsert { id: id.into(), revision: 1, digest: content_digest(text) },
        None,
    )
}
