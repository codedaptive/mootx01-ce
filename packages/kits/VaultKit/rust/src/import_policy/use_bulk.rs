//! `use_bulk`: whether a source is written bulk or streamed per item.

use super::STREAM_THRESHOLD;

/// Whether a source of `item_count` items should be written bulk (`true`) or
/// streamed per-item (`false`). Consulted only by `VaultBridge`; `PalaceBridge`
/// and `JsonImportBridge` write bulk unconditionally, windowed by `BULK_WINDOW`.
pub fn use_bulk(item_count: usize) -> bool {
    item_count <= STREAM_THRESHOLD
}
