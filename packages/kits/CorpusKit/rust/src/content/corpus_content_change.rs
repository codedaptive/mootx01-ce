// corpus_content_change.rs: `CorpusContentChange`, one entry of the content change feed.

use super::CorpusContentId;

/// One entry of the content change feed. Identity/revision/digest ONLY —
/// never text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorpusContentChange {
    Upsert {
        id: CorpusContentId,
        revision: i64,
        digest: String,
    },
    Remove {
        id: CorpusContentId,
        revision: i64,
    },
}

impl CorpusContentChange {
    pub fn id(&self) -> &str {
        match self {
            CorpusContentChange::Upsert { id, .. } | CorpusContentChange::Remove { id, .. } => id,
        }
    }

    pub fn revision(&self) -> i64 {
        match self {
            CorpusContentChange::Upsert { revision, .. }
            | CorpusContentChange::Remove { revision, .. } => *revision,
        }
    }
}
