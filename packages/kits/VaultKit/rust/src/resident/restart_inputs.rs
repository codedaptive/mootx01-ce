//! `RestartInputs`: what the import decides a startup note with no baseline
//! against.

use std::collections::HashMap;

use uuid::Uuid;

use crate::vault_export_manifest::VaultExportManifest;

/// The startup preview's lineages and the export manifest read for the
/// restart. Both are empty unless startup classification applies.
#[derive(Default)]
pub(super) struct RestartInputs {
    /// Each stable source key to the lineage the startup preview resolved.
    pub(super) lineages: HashMap<String, Uuid>,
    /// The export manifest read for the restart.
    pub(super) manifest: Option<VaultExportManifest>,
}
