//! Fixtures shared by the tests in `owner_text_boundary_tests`.

use super::*;
use genius_locus_kit::{EstateBackend, EstateRecord, EstateRecordKind};

/// A registered estate whose database file holds bytes that are not SQLite
/// and whose install key path holds a directory.
pub(super) fn unreadable_estate(root: &std::path::Path) -> EstateRecord {
    let record = EstateRecord::with("fixture", &root.join("fixture"), EstateRecordKind::Registered, EstateBackend::Sqlite);
    unopenable_estate::write_unopenable_estate(&record.database_path());
    record
}

pub(super) fn owner_of(cause: &StepCause) -> Option<&'static str> {
    match cause { StepCause::OwnerText { owner, .. } => Some(owner), _ => None }
}
