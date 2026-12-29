use crate::KGFactIdentityBackfillReport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocusKitSchemaUpgradeReport {
    pub stored_version: i32,
    pub reached_version: i32,
    pub hops_applied: Vec<i32>,
    pub identity_backfill: Option<KGFactIdentityBackfillReport>,
}
