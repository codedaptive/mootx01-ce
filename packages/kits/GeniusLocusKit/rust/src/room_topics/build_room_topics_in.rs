use super::room_topic_eligible_in;
use crate::signal_read::SignalReadError;
use crate::EstateCoordinator;
use corpus_kit::content::content_digest;
use corpus_kit::CorpusContentEngine;
use corpus_kit_providers::room_topic_store::{RoomTopicBuildOptions, RoomTopicBuildReport,
    RoomTopicDocument, RoomTopicStore};
use locus_kit::estate::Estate;
use std::sync::atomic::AtomicBool;

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_room_topics_in(estate: &Estate, corpus: &CorpusContentEngine, room_id: &str,
    cohort: &[RoomTopicDocument], membership: &[(String, String, i64, i64)], now_millis: i64,
    options: &RoomTopicBuildOptions, should_cancel: &AtomicBool) -> Result<RoomTopicBuildReport, SignalReadError> {
    let (storage, vectors, _) = corpus.scoped_lsa_resources();
    let revision = room_topic_revision(cohort, room_id);
    RoomTopicStore::new(storage, vectors).build(room_id, &revision, cohort, options,
        now_millis, || {
            let current = room_topic_eligible_in(estate, room_id, options.max_documents)
                .map_err(|e| e.to_string())?;
            Ok(EstateCoordinator::room_topic_membership(&current) == membership)
        }, should_cancel).map_err(SignalReadError::Underlying)
}

fn room_topic_revision(rows: &[RoomTopicDocument], room_id: &str) -> String {
    let identities = rows.iter().map(|r| format!("{}:{}:{}:{}:{}:{}",
        r.id, r.chest_id, r.revision, r.digest, r.raw_state, r.raw_sensitivity))
        .collect::<Vec<_>>().join("\n");
    content_digest(&format!("{}\n{identities}", room_id.to_lowercase()))
}
