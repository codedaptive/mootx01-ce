use super::{malformed, required_text};
use crate::error::CorpusKitResult;
use persistence_kit::StorageRow;
use uuid::Uuid;

pub(super) fn canonical_chunk_id(row: &StorageRow) -> CorpusKitResult<()> {
    let value = required_text(row, "chunk_id")?;
    let id = Uuid::parse_str(value).map_err(|_| malformed("invalid chunk UUID"))?;
    if id.hyphenated().to_string() != value {
        return Err(malformed("chunk UUID is not canonical lowercase hyphenated text"));
    }
    Ok(())
}
