//! `V2VaultJobTerminal`: a vault job's terminal receipt.

/// Typed terminal receipt for a vault job.  The Rust worker is synchronous,
/// so the concrete vault adapter supplies one of these at launch/poll time
/// instead of manufacturing a running result or re-reading runner text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2VaultJobTerminal {
    Imported {
        drawers_written: u64,
        drawers_updated: u64,
        items_skipped: u64,
        tunnels_created: u64,
        fdc_classified: u64,
        fdc_unclassified: u64,
        drawers_skipped_unchanged: u64,
        drawers_skipped_tombstoned: u64,
    },
    Exported { note_count: u64, exported_at: String },
}
