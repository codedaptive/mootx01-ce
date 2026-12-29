// withhold_failed_keyword_content.rs:
// `CorpusContentEngine::withhold_failed_keyword_content`, withdrawing the records
// whose keyword postings failed at flush time from a drained batch.

use super::*;

impl CorpusContentEngine {
    /// A record whose keyword postings failed at flush time is not indexed:
    /// withdraw its checkpoint, counts fold and encode report, reply its
    /// upsert jobs `Blocked`, and remember the content as owed so the reindex
    /// sweep re-enqueues it. The other records of the batch are untouched.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn withhold_failed_keyword_content(
        &self,
        batch: &[Job],
        failed: &[String],
        checkpoints: &mut Vec<CorpusIndexState>,
        counts_updates: &mut Vec<(String, i64, String, String)>,
        prepared_upserts: &mut HashSet<(String, i64, String)>,
        encoded_ids: &mut Vec<String>,
        completions: &mut [(JobId, ObservationStatus)],
    ) {
        for content_id in failed {
            checkpoints.retain(|checkpoint| &checkpoint.content_id != content_id);
            counts_updates.retain(|(id, _, _, _)| id != content_id);
            prepared_upserts.retain(|(id, _, _)| id != content_id);
            encoded_ids.retain(|id| id != content_id);
            for job in batch {
                let Ok(payload) = serde_json::from_slice::<ContentIndexJob>(&job.payload) else {
                    continue;
                };
                if &payload.content_id != content_id
                    || payload.kind != ContentIndexJobKind::Upsert
                {
                    continue;
                }
                for completion in completions.iter_mut() {
                    if completion.0 == job.id {
                        completion.1 = ObservationStatus::Blocked;
                    }
                }
            }
            self.note_blocked_content(content_id, ContentIndexJobKind::Upsert, None);
        }
    }
}
