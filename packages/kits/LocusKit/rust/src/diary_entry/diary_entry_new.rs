use super::DiaryEntry;

impl DiaryEntry {
    /// Construct an entry with `operational_bitmap = 0`, no tombstone fields, and no
    /// explicit reward.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: String,
        agent_name: String,
        entry: String,
        topic: String,
        wing: String,
        room: String,
        filed_at: i64,
        embedding_model_id: String,
    ) -> Self {
        DiaryEntry {
            id,
            agent_name,
            entry,
            topic,
            wing,
            room,
            filed_at,
            embedding_model_id,
            tombstoned_at: None,
            removed_by_batch: None,
            operational_bitmap: 0,
            reward: None,
            reward_provenance: None,
        }
    }
}
