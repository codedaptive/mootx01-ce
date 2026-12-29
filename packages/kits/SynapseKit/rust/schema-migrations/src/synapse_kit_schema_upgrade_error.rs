mod impl_from_schema_migration_error_for_synapse_kit_schema_upgrade_error;

use persistence_kit_schema_migrations::SchemaUpgradeNotAdmitted;
use synapsekit::SynapseKitError;

#[derive(Debug, PartialEq)]
pub enum SynapseKitSchemaUpgradeError {
    NotAdmitted(SchemaUpgradeNotAdmitted),
    Store(SynapseKitError),
}
