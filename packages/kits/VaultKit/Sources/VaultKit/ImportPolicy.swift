// ImportPolicy.swift
//
// The single source of truth for the import write-strategy policy shared by
// every import bridge: PalaceBridge (MemPalace read directly), JsonImportBridge
// (the JSON seed file), and VaultBridge (Obsidian / OKF / Markdown vaults and the
// MemPalace-through-NoteIR import). Bridges differ only in how they read a source
// and build CaptureFrames. The downstream is identical for all of them:
// capture → enqueue → drain → encode. Adding a bridge must not re-invent the
// write strategy.

/// The import write-strategy policy. SPEED (foreground/background drain QoS) is
/// caller-declared per import and lives on `EncodeSpeed`. The WRITE strategy
/// (bulk transaction vs per-item stream) is chosen automatically by source size
/// via `streamThreshold` for NoteIR vault imports, never by the caller.
enum ImportPolicy {
    /// Rows per bulk `captureBatch` transaction (not user-controlled).
    /// PalaceBridge and JsonImportBridge submit frames in windows of this size, one
    /// transaction per window, so no single transaction holds the SQLite write gate
    /// for long. VaultBridge does not window: a source at or below `streamThreshold`
    /// is one transaction (see `useBulk`). Other writers on the estate connection
    /// (the encode drain, the import tail's lexicon builds, a following import part)
    /// queue behind an open transaction. Hold time grows linearly with rows (bitmap
    /// writes and audit events per drawer; 10,000 rows held the gate for 10 to 18 s
    /// in a debug build), so the window is sized by hold time, not memory. A
    /// windowed source of n rows splits into ceil(n / 2_000) sequential transactions.
    /// Atomicity is per window: a failure rolls back only the current window, and
    /// earlier windows stay committed. That is acceptable for import, which is
    /// lineage-idempotent and re-runnable.
    static let bulkWindow = 2_000

    /// Source-size gate for the per-item streaming write strategy. Only VaultBridge
    /// consults it, through `useBulk`, for its vault and NoteIR imports. It is
    /// VaultBridge's large-source safety valve: above it, the source streams per
    /// item, so no single transaction spans it. PalaceBridge and JsonImportBridge
    /// have no such gate; their transactions are bounded by `bulkWindow`.
    static let streamThreshold = 250_000

    /// Whether a source of `itemCount` items should be written bulk (`true`) or
    /// streamed per-item (`false`). Consulted only by VaultBridge; PalaceBridge and
    /// JsonImportBridge write bulk unconditionally, windowed by `bulkWindow`.
    static func useBulk(itemCount: Int) -> Bool {
        itemCount <= streamThreshold
    }
}
