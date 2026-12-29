// Stamps the 1.0 -> 1.1 hop's target format when the found stamp is below it.

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use persistence_kit::Storage;
use std::sync::Arc;

use super::{SharedContentMigrationError, SharedContentMigrationState};

/// Stamp the estate format V1_1, the target of the 1.0 -> 1.1 hop this
/// migration is, only when `found_format` (the stamp read before this run wrote
/// anything) is present and below V1_1. An absent stamp is a new database or an
/// initialized estate whose stamp is missing; this step writes nothing for
/// either, because stamping them belongs to provisioning and the chain, not to
/// this hop. A stamp at or
/// above V1_1 belongs to a later hop and is never lowered. `state` labels a
/// stamp-write failure.
pub(super) fn stamp_hop_target_if_below(
    storage: &Arc<dyn Storage>,
    found_format: Option<EstateFormatVersion>,
    now_millis: i64,
    state: SharedContentMigrationState,
) -> Result<(), SharedContentMigrationError> {
    match found_format {
        Some(found) if found < EstateFormatVersion::V1_1 => {
            EstateFormatStore::new(Arc::clone(storage))
                .stamp(EstateFormatVersion::V1_1, now_millis)
                .map_err(|error| SharedContentMigrationError::StorageFailure {
                    state,
                    reason: format!("estate-format stamp: {error}"),
                })
        }
        _ => Ok(()),
    }
}
