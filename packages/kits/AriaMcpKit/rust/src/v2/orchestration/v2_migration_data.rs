//! The typed result of a migration run.
use serde::Serialize;
use uuid::Uuid;

use super::{V2BenchmarkReport, V2DisqualifiedMigration, V2MigrationRanking};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct V2MigrationData {
    pub reports: Vec<V2BenchmarkReport>,
    pub winner_branch_id: Option<Uuid>,
    pub winner_plan_name: Option<String>,
    pub rankings: Vec<V2MigrationRanking>,
    pub disqualified: Vec<V2DisqualifiedMigration>,
}
