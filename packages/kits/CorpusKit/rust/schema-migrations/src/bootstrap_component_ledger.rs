use crate::migrate_admitted::migrate_admitted;
use crate::CorpusSchemaUpgradeError;
use persistence_kit::{SchemaDeclaration, Storage};
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;

/// Record `component`, the frozen copy, at its split version in a store whose legacy profile
/// ladder has already brought the component's tables to that layout. The component's own ladder
/// runs any later hop from there. The stamp declares no tables, so PersistenceKit records the
/// row and runs no DDL; a declaration with tables would be refused, because they are there
/// without a row.
pub(crate) fn bootstrap_component_ledger(
    storage: &dyn Storage,
    component: &SchemaDeclaration,
    admission: &SchemaUpgradeAdmission,
    step: &str,
) -> Result<(), CorpusSchemaUpgradeError> {
    let stamp = SchemaDeclaration::new(component.kit_id.clone(), component.version, vec![]);
    migrate_admitted(storage, &stamp, admission, step)
}
