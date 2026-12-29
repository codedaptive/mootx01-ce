//! `STREAM_THRESHOLD`: the source-size gate for per-item streaming.

/// Source-size gate for the per-item streaming write strategy. Only `VaultBridge`
/// consults it, through `use_bulk`. It is `VaultBridge`'s large-source safety
/// valve: above it, the source streams per item, so no single transaction spans
/// it. `PalaceBridge` and `JsonImportBridge` have no such gate; their transactions
/// are bounded by `BULK_WINDOW`.
pub const STREAM_THRESHOLD: usize = 250_000;
