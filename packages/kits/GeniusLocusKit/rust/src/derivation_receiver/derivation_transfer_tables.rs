//! `DerivationTransferTables`: the tables a derivation sync declares.

use convergence_kit::types::{ConflictPolicy, SyncedTable};

pub struct DerivationTransferTables;
impl DerivationTransferTables {
    pub fn source_and_artifact_tables() -> Vec<SyncedTable> {
        let mut source = vec![
            SyncedTable::new("drawers", "id"),
            SyncedTable::new("nodes", "id"),
            SyncedTable::new("kg_facts", "id").with_conflict_policy(ConflictPolicy::AppendOnly).with_tombstones(),
        ];
        source.extend(Self::tables());
        source
    }
    pub const KIT_ID: &'static str = "MootEstateDerivedV1";
    pub fn manifest(zone: &str) -> convergence_kit::SyncManifest {
        let mut tables = Self::source_and_artifact_tables();
        tables.push(SyncedTable::new("tunnels","id"));
        tables.push(SyncedTable::new("diary","id").with_conflict_policy(ConflictPolicy::AppendOnly));
        convergence_kit::SyncManifest::new(Self::KIT_ID,crate::hydration::composite_schema().version,zone,tables)
    }
    pub fn tables() -> Vec<SyncedTable> {
        let mut tables = vec![SyncedTable::new("model_provider_registrations","id"),
            SyncedTable::new("derivation_work_claims","id")];
        // `quality_rank` is this device's own acceptance rank, never a peer's
        // (`DerivationStore::schema_declaration`), so it does not sync.
        tables.push(SyncedTable::new("derivation_results","id").with_conflict_policy(ConflictPolicy::AppendOnly)
            .with_tombstones().with_excluded_columns(["quality_rank"]));
        tables.extend([
            ("derivation_result_parts", "id"),
            ("fact_derivation_bindings", "id"),
            ("kg_fact_canonical_values", "fact_id"),
        ].into_iter().map(|(table, key)| SyncedTable::new(table,key)
            .with_conflict_policy(ConflictPolicy::AppendOnly).with_tombstones()));
        tables
    }
}
