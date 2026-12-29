// content_index_job.rs: `ContentIndexJob`, the async index-work payload, and its `from_change`.

use super::*;

/// The async index-work payload: identity/revision/digest/cursor, never text.
/// The serde keys are the wire format the Swift port's Codable keys share.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentIndexJob {
    pub kind: ContentIndexJobKind,
    #[serde(rename = "contentID")]
    pub content_id: CorpusContentId,
    pub revision: i64,
    pub digest: Option<String>,
    pub cursor: Option<String>,
}

impl ContentIndexJob {
    pub fn from_change(change: &CorpusContentChange, cursor: Option<String>) -> Self {
        match change {
            CorpusContentChange::Upsert {
                id,
                revision,
                digest,
            } => ContentIndexJob {
                kind: ContentIndexJobKind::Upsert,
                content_id: id.clone(),
                revision: *revision,
                digest: Some(digest.clone()),
                cursor,
            },
            CorpusContentChange::Remove { id, revision } => ContentIndexJob {
                kind: ContentIndexJobKind::Remove,
                content_id: id.clone(),
                revision: *revision,
                digest: None,
                cursor,
            },
        }
    }
}
