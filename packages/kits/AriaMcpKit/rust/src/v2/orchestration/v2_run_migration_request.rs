//! The decoded `moot_migration_run` arguments.
use uuid::Uuid;

use super::{V2MigrationEntry, V2MigrationPlan};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2RunMigrationRequest {
    pub corpus_name: String,
    pub entries: Vec<V2MigrationEntry>,
    pub plans: Vec<V2MigrationPlan>,
    pub estate_id: Option<Uuid>,
}
