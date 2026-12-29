//! JsonImportBridge — the fourth import lane (seed-file JSON, schema v1).
//!
//! Accepts the byte-identical input set in every port, rejects with
//! byte-identical error messages, and lands byte-identical estate inventories
//! for the same seed file. The determinism verification script compares the
//! ports' output.
//!
//! Sits beside the three shipping lanes (Obsidian/Markdown via VaultBridge,
//! MemPalace via PalaceBridge, GKF via the exchange adapter) and follows
//! their common bulk-import topology with three deliberate mutations:
//!
//!   1. TOTAL PRE-WRITE VALIDATION replaces count-and-skip guards. The seed
//!      file is machine-generated interchange: any schema violation means
//!      the producer is broken, so the import performs ZERO writes and
//!      returns one error naming the FIRST offending element. Never a
//!      partial estate.
//!   2. FILE ORDER IS INGESTION ORDER. `records` array order is semantic
//!      (supersession chains, timelines); the importer never sorts.
//!   3. THE IMPORTER ENDS AT ENCODE ENQUEUE. Drain barrier and dream are
//!      caller protocol steps (the seed-run protocol), not import steps.
//!
//! The canonical schema definition ships with this code at
//! `docs/reference/VAULTKIT_JSON_IMPORT_FORMAT.md`.

mod build_frames;
mod err;
mod first_mismatch;
mod import_defaults;
mod import_seed;
mod import_seed_windowed;
mod json_import_bridge_new;
mod json_import_limits;
mod json_import_limits_default;
mod json_import_report;
mod json_seed_fact;
mod json_seed_file;
mod json_seed_file_parse;
mod json_seed_record;
mod json_seed_tunnel;
mod json_value_helpers;
mod occupied_lineage_ids;
mod parse_fact;
mod parse_record;
mod parse_tunnel;
mod parse_utc_iso8601_ms;
mod present_record;
mod present_records;
mod seed_import_request;
mod seed_lineage_ids;
mod supported_format_version;
mod write_receipt;

pub use build_frames::build_frames;
pub use first_mismatch::first_mismatch;
pub use json_import_limits::JsonImportLimits;
pub use json_import_report::JsonImportReport;
pub use json_seed_fact::JsonSeedFact;
pub use json_seed_file::JsonSeedFile;
pub use json_seed_record::JsonSeedRecord;
pub use json_seed_tunnel::JsonSeedTunnel;
pub use present_record::PresentRecord;
pub use seed_lineage_ids::seed_lineage_ids;
pub use supported_format_version::SUPPORTED_FORMAT_VERSION;
pub(crate) use seed_import_request::SeedImportRequest;

use std::sync::{Arc, Mutex};

use genius_locus_kit::coordinator::EstateCoordinator;

pub struct JsonImportBridge {
    coordinator: Arc<Mutex<EstateCoordinator>>,
    limits: JsonImportLimits,
}

// MARK: - Tests

#[cfg(test)]
#[path = "json_import_bridge_tests.rs"]
mod tests;
