//! GLK's answers to LocusKit's derivation-acceptance questions (R-305).

use std::sync::Arc;

use locus_kit::error::LocusKitError;
use locus_kit::fact_derivation_acceptance_source::{FactDerivationAcceptancePointer, FactDerivationAcceptanceSource};
use persistence_kit::{Column, Storage, StorageError, StoragePredicate, TypedValue};

/// Answers, from GLK's own tables on one storage, whether the estate format
/// carries the binding protocol and which result a work key has accepted
/// (R-305: GLK owns those tables, so LocusKit asks GLK instead of reading them).
///
/// The answers are the ones LocusKit's direct reads give, so a fact visible
/// without the source stays visible with it, and a hidden one stays hidden.
pub struct GlkFactDerivationAcceptanceSource {
    storage: Arc<dyn Storage>,
}

impl GlkFactDerivationAcceptanceSource {
    /// A source that reads GLK's estate-format and acceptance tables from `storage`.
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        Self { storage }
    }
}

impl FactDerivationAcceptanceSource for GlkFactDerivationAcceptanceSource {
    /// False when the `GLKEstateFormat` ledger is zero, read before any table:
    /// a `glk_estate_format` table under another kit's ledger does not count.
    /// Otherwise true iff the registered format is 1.11 or later; a missing or
    /// malformed format row is an error.
    fn carries_binding_protocol_by_estate_format(&self) -> Result<bool, LocusKitError> {
        if self.storage.current_schema_version_for("GLKEstateFormat").map_err(storage_error)? == 0 {
            return Ok(false);
        }
        let rows = self.storage.row_store().query("glk_estate_format",
            Some(&StoragePredicate::Eq(Column::new("glk_estate_format", "id"), TypedValue::Text("estate-format".into()))),
            &[], Some(1), None).map_err(storage_error)?;
        let Some(row) = rows.first() else {
            return Err(LocusKitError::InvalidContent("registered estate format missing".into()));
        };
        let (Some(TypedValue::Int(major)), Some(TypedValue::Int(minor))) = (row.get("major"), row.get("minor")) else {
            return Err(LocusKitError::InvalidContent("registered estate format malformed".into()));
        };
        Ok(*major > 1 || (*major == 1 && *minor >= 11))
    }

    /// The raw `derivation_acceptance` row for the digest, unchecked: no
    /// result, quality or revision validation. `None` when there is no row,
    /// or when its columns are not text (LocusKit's direct read hides the
    /// fact then too).
    fn acceptance_pointer(&self, work_key_digest: &str) -> Result<Option<FactDerivationAcceptancePointer>, LocusKitError> {
        let rows = self.storage.row_store().query("derivation_acceptance",
            Some(&StoragePredicate::Eq(Column::new("derivation_acceptance", "work_key_digest"), TypedValue::Text(work_key_digest.into()))),
            &[], Some(1), None).map_err(storage_error)?;
        Ok(rows.first().and_then(|row| match (row.get("result_id"), row.get("source_revision_digest")) {
            (Some(TypedValue::Text(result_id)), Some(TypedValue::Text(revision))) =>
                Some(FactDerivationAcceptancePointer::new(result_id.as_str(), revision.as_str())),
            _ => None,
        }))
    }
}

/// LocusKit's mapping of a storage failure, so errors match its direct reads.
fn storage_error(error: StorageError) -> LocusKitError {
    LocusKitError::Storage(error)
}
