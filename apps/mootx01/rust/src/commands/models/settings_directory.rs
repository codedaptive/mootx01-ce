//! commands/models/settings_directory.rs — the settings directory `serve` reads for an estate record.

use std::path::PathBuf;

use genius_locus_kit::{EstateCatalog, EstateRecordKind};

/// The settings directory `serve` reads for `record`: the estate's own
/// directory for a transient estate, the configuration directory otherwise.
pub fn settings_directory(record: &genius_locus_kit::EstateRecord) -> PathBuf {
    if record.kind == EstateRecordKind::Transient { record.directory.clone() } else { EstateCatalog::configuration_directory() }
}
