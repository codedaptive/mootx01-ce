use super::RoomTopicCandidate;
use crate::signal_read::{signal_underlying, SignalReadError};
use corpus_kit::CorpusContentEngine;
use corpus_kit_providers::room_topic_store::RoomTopicDocument;

pub(crate) fn room_topic_documents_in(corpus: &CorpusContentEngine, eligible: Vec<RoomTopicCandidate>)
    -> Result<Vec<RoomTopicDocument>, SignalReadError> {
    let (_, _, source) = corpus.scoped_lsa_resources();
    let ids: Vec<&str> = eligible.iter().map(|r| r.id.as_str()).collect();
    let records = source.records_for(&ids).map_err(signal_underlying)?;
    let mut out = Vec::new();
    for candidate in eligible {
        if let Some(record) = records.get(&candidate.id) {
            out.push(RoomTopicDocument { id: record.id.clone(), chest_id: candidate.chest_id,
                revision: record.revision, digest: record.digest.clone(),
                text: record.effective_dense_text().into(), raw_state: candidate.state,
                raw_sensitivity: candidate.tier });
        }
    }
    Ok(out)
}
