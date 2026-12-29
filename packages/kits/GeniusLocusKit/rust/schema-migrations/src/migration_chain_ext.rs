
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use crate::{AdmittedEstate, MigrationChainError, MigrationChainReport};

pub trait MigrationChainExt {
    fn continue_upgrade(
        &mut self,
        handle: &genius_locus_kit::handle::EstateHandle,
        admitted: AdmittedEstate,
        admission: Option<&SchemaUpgradeAdmission>,
        queue: &queuekit::QueueKit<Box<dyn queuekit::QueueBackend>>,
        now_millis: i64,
        models: Vec<corpus_kit::EmbeddingModelConfig>,
    ) -> Result<MigrationChainReport, MigrationChainError>;
    fn run_migration_chain(
        &mut self,
        handle: &genius_locus_kit::handle::EstateHandle,
        now_millis: i64,
        models: Vec<corpus_kit::EmbeddingModelConfig>,
    ) -> Result<MigrationChainReport, MigrationChainError>;
    fn upgrade_estate(
        &mut self,
        handle: &genius_locus_kit::handle::EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        queue: &queuekit::QueueKit<Box<dyn queuekit::QueueBackend>>,
        now_millis: i64,
        models: Vec<corpus_kit::EmbeddingModelConfig>,
    ) -> Result<MigrationChainReport, MigrationChainError>;
    fn create_current_layout(
        &mut self,
        handle: &genius_locus_kit::handle::EstateHandle,
        new_database: genius_locus_kit::NewEstateDatabase,
        now_millis: i64,
    ) -> Result<MigrationChainReport, MigrationChainError>;
}
