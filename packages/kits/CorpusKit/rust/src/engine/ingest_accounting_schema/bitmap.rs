use super::{malformed, required_int, V1_BITS};
use crate::error::CorpusKitResult;
use persistence_kit::StorageRow;

pub(super) fn bitmap(row: &StorageRow, name: &str) -> CorpusKitResult<i64> {
    let value = required_int(row, name)?;
    if value & !V1_BITS != 0 {
        return Err(malformed(format!("unknown v1 bits in {name}")));
    }
    Ok(value)
}
