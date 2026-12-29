use crate::upgrade_declaration::upgrade_declaration;
use crate::{SynapseKitSchemaUpgradeError, SynapseKitSchemaUpgradeReport};
use persistence_kit::Storage;
use persistence_kit_schema_migrations::{SchemaUpgradeAdmission, SchemaUpgradeNotAdmitted};
use synapsekit::{VectorRepresentationClaims, VectorStore};

pub fn upgrade_synapse_kit_schema(
    storage: &dyn Storage,
    admission: Option<&SchemaUpgradeAdmission>,
) -> Result<SynapseKitSchemaUpgradeReport, SynapseKitSchemaUpgradeError> {
    let admission = admission.ok_or(SynapseKitSchemaUpgradeError::NotAdmitted(SchemaUpgradeNotAdmitted))?;
    VectorStore::prepare_schema_ledger(storage).map_err(SynapseKitSchemaUpgradeError::Store)?;
    VectorRepresentationClaims::prepare_schema_ledger(storage).map_err(SynapseKitSchemaUpgradeError::Store)?;
    Ok(SynapseKitSchemaUpgradeReport {
        vector_store: upgrade_declaration(storage, &VectorStore::schema_declaration(), admission)?,
        claims: upgrade_declaration(storage, &VectorRepresentationClaims::schema_declaration(), admission)?,
    })
}
