//! `VectorStore`: kit identity and schema-ledger preparation.

use super::*;

impl VectorStore {
    /// The kit id this store's schema-version ledger row is keyed by. The
    /// single source for `schema_declaration().kit_id`; `FORMER_KIT_IDS`
    /// lists the ids that row carried under earlier names of the kit.
    pub const KIT_ID: &'static str = "SynapseKit";

    pub const FORMER_KIT_IDS: &'static [&'static str] = &["VectorKit"];

    pub fn prepare_schema_ledger(storage: &dyn Storage) -> Result<(), SynapseKitError> {
        prepare_schema_ledger_for(storage, Self::FORMER_KIT_IDS, Self::KIT_ID)
    }
}
