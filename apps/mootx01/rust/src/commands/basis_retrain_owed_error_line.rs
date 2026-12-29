//! commands/basis_retrain_owed_error_line.rs — the line `mootx01 drain` prints
//! when GLK's `basis_retrain_owed` check fails. The Swift port
//! (`DrainCommand+settle.swift`) catches the owed check, the enqueue and the
//! pay in one `catch`: `ClosedEstateLine` on `estateNotOpen`, else one warning.
//! GLK's `basis_retrain_owed` answers `Ok(false)` for a handle not in its
//! registry, so the `EstateNotOpen` arm mirrors Swift's catch rather than a
//! path Rust reaches today; the check's only error today is
//! `Verb(UnderlyingEstateFailure)`.

use genius_locus_kit::{GeniusLocusKitError, VerbDispatchError};

use super::closed_estate_line::closed_estate_line;

/// The closed-estate line for `EstateNotOpen` (taken as the
/// `GeniusLocusKitError` case it stands for, so the text is the one
/// `closed_estate_line` prints for the enqueue and pay), else the warning with
/// the error's Display text.
pub(crate) fn basis_retrain_owed_error_line(error: &VerbDispatchError) -> String {
    match error {
        VerbDispatchError::EstateNotOpen { estate_uuid } => closed_estate_line(
            "drain",
            "basis retrain",
            &GeniusLocusKitError::EstateNotOpen { estate_uuid: *estate_uuid },
        ),
        _ => None,
    }
    .unwrap_or_else(|| format!("mootx01 drain warning: basis retrain error: {error} — continuing"))
}

#[cfg(test)]
#[path = "basis_retrain_owed_error_line_tests.rs"]
mod tests;
