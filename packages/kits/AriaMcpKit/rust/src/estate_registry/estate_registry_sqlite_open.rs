//! `EstateRegistry::open_sqlite`: the open behind every public SQLite constructor.

use std::sync::Arc;

use genius_locus_kit_migrations::MigrationChainReport;
use persistence_kit::EstateEncryptionConfig;

use super::{open_sqlite_estate, EstateOpening, EstateRegistry};

impl EstateRegistry {
    pub(super) fn open_sqlite(
        path: &str,
        owner: &str,
        opening: EstateOpening,
        encryption_config: EstateEncryptionConfig,
        offline_upgrade: bool,
        now_millis: i64,
    ) -> Result<(Self, MigrationChainReport, bool), String> {
        let coord = Arc::new(std::sync::Mutex::new(Self::coordinator()));
        // The process admission ledger and the estate's `encoder` settings,
        // before `coord.open` activates its encoders, so every encoder program
        // (the recall encoder, and the bulk lanes' own when the units differ)
        // is charged. These are coordinator-wide, so the constructor that creates the
        // coordinator sets them once; `open_mount` never sets them.
        coord.lock().unwrap().set_runtime_accounting_context(Some(crate::runtime_accounting::context()));
        coord.lock().unwrap().set_encoder_compute_units(opening.encoder_compute_units);
        // Production model-directory resolver, installed before `coord.open`
        // and the semantic-recall wiring in `open_sqlite_estate`: the wiring
        // acts on the manifest's `embedding_provider = "encoder"` by building
        // the span encoder from the active registry row, and it can only find
        // the bundled model through this resolver (the coordinator's default
        // answers None for every id, which leaves recall lexical-only).
        // Install-wide models live in the configuration directory, whichever
        // estate is opened; the estate's own directory holds only estate files.
        coord.lock().unwrap().set_model_directory_resolver(Box::new(
            genius_locus_kit::BundledModelDirectoryResolver::new(
                genius_locus_kit::EstateCatalog::configuration_directory(),
            ),
        ));
        let (default_estate, chain_report, created) =
            open_sqlite_estate(&coord, path, owner, opening, encryption_config, offline_upgrade, now_millis)?;
        Ok((Self::assemble(default_estate), chain_report, created))
    }
}
