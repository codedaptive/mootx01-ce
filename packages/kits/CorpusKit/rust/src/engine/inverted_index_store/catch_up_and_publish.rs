use super::{replay_remainder::BM25_REPLAY_REMAINDER, InvertedIndexStore};
use crate::BM25ResidentIndex;

impl InvertedIndexStore {
    pub(crate) fn catch_up_and_publish(&self, mut index: BM25ResidentIndex, token: u64) -> bool {
        let mut offset = 0;
        while let Some(batch) = self.logged_changes(token, offset) {
            if batch.len() <= BM25_REPLAY_REMAINDER {
                return self.publish_caught_up(index, token, offset);
            }
            if !batch.iter().all(|change| index.apply(change)) {
                self.close_aside_log(token);
                return false;
            }
            offset += batch.len();
        }
        false
    }
}
