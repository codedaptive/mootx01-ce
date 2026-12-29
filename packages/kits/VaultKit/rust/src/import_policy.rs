//! import_policy.rs — the two write-strategy knobs shared by the import bridges.
//!
//! Three bridges write imports: `PalaceBridge` (palace_bridge, MemPalace read
//! directly), `JsonImportBridge` (json_import_bridge, the JSON seed file), and
//! `VaultBridge` (vault_bridge, Obsidian / OKF / Markdown vaults and the
//! MemPalace-through-NoteIR import). Each reads its own source and builds
//! CaptureFrames; the downstream is identical for all of them
//! (capture → enqueue → drain → encode). This module holds the knobs they
//! share, so no bridge re-invents the write strategy.
//!
//! Knob 1, `BULK_WINDOW`, sizes the bulk transactions of `PalaceBridge` and
//! `JsonImportBridge`: both submit their frames in `BULK_WINDOW` windows. Knob 2,
//! `STREAM_THRESHOLD` with `use_bulk`, is the source-size gate that picks bulk or
//! per-item streaming, and only `VaultBridge` consults it. A source at or below
//! the gate is one `capture_batch` transaction in `VaultBridge`, with no
//! windowing; above it, `VaultBridge` streams per item.

mod bulk_window;
mod stream_threshold;
mod use_bulk;

pub use bulk_window::BULK_WINDOW;
pub use stream_threshold::STREAM_THRESHOLD;
pub use use_bulk::use_bulk;
