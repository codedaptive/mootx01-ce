//! `prepare_schema_ledger_for`: move a kit's schema-ledger row to its current id.

use super::*;

pub(crate) fn prepare_schema_ledger_for(
    storage: &dyn Storage,
    former_kit_ids: &[&str],
    kit_id: &str,
) -> Result<(), SynapseKitError> {
    for former_kit_id in former_kit_ids {
        let outcome = storage
            .rename_schema_kit(former_kit_id, kit_id)
            .map_err(|e| {
                SynapseKitError::StoreUnavailable(format!(
                    "schema-version ledger rename {former_kit_id} → {kit_id} failed: {e:?}"
                ))
            })?;
        match outcome {
            SchemaKitRenameOutcome::Renamed { .. } | SchemaKitRenameOutcome::NoRow => {}
            SchemaKitRenameOutcome::Conflict {
                old_version,
                new_version,
            } => {
                eprintln!(
                    "synapsekit: schema-version ledger carries rows under both {former_kit_id} \
                     (v{old_version}) and {kit_id} (v{new_version}); both left in place, \
                     migrating under {kit_id}"
                );
            }
        }
    }
    Ok(())
}
