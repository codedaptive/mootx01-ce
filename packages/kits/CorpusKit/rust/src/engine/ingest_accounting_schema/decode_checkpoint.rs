use super::{
    decode_bindings, decode_snapshot, malformed, nonnegative, required_blob, required_int, required_text,
    required_timestamp, CorpusAccountingCheckpoint,
};
use crate::error::CorpusKitResult;
use persistence_kit::StorageRow;

pub(super) fn decode_checkpoint(row: &StorageRow) -> CorpusKitResult<CorpusAccountingCheckpoint> {
    let scope_kind = required_text(row, "scope_kind")?;
    let resource_id = required_text(row, "resource_id")?;
    match (scope_kind, resource_id) {
        ("estate", "") => (),
        ("model", id) if !id.is_empty() => (),
        _ => return Err(malformed("invalid checkpoint scope or resource identity")),
    }
    let bootstrap_version = nonnegative(required_int(row, "bootstrap_version")?)?;
    let accounting_epoch = nonnegative(required_int(row, "accounting_epoch")?)?;
    let revision = nonnegative(required_int(row, "revision")?)?;
    let last_admission_sequence = nonnegative(required_int(row, "last_admission_sequence")?)?;
    let maintenance_state = required_text(row, "maintenance_state")?;
    let valid_state = match maintenance_state {
        "unbootstrapped" => bootstrap_version == 0 && accounting_epoch == 0
            && revision == 0 && last_admission_sequence == 0,
        "building" | "durable" | "retired" => bootstrap_version == 0
            && accounting_epoch > 0 && revision > 0,
        "ready" => bootstrap_version == 1 && accounting_epoch > 0 && revision > 0,
        _ => false,
    };
    if !valid_state {
        return Err(malformed("invalid checkpoint state or counters"));
    }
    let model_versions = decode_bindings(required_blob(row, "model_versions")?)?;
    if (scope_kind == "estate" && !model_versions.is_empty())
        || (scope_kind == "model" && last_admission_sequence != 0)
    {
        return Err(malformed("checkpoint has invalid bindings or admission sequence for its scope"));
    }
    let snapshot_bytes = required_blob(row, "snapshot")?;
    let snapshot = if maintenance_state == "unbootstrapped" {
        if !snapshot_bytes.is_empty() {
            return Err(malformed("unbootstrapped checkpoint has a stored snapshot"));
        }
        None
    } else {
        Some(decode_snapshot(snapshot_bytes)?)
    };
    Ok(CorpusAccountingCheckpoint {
        scope_kind: scope_kind.to_string(),
        resource_id: resource_id.to_string(),
        bootstrap_version,
        accounting_epoch,
        revision,
        last_admission_sequence,
        maintenance_state: maintenance_state.to_string(),
        model_versions,
        snapshot,
        updated_at_millis: required_timestamp(row, "updated_at")?,
    })
}
