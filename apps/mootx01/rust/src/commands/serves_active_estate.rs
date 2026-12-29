//! commands/serves_active_estate.rs — whether a serve is a serve of the active estate.

use genius_locus_kit::{EstateCatalog, EstateRecord};

/// Whether a serve is a serve of the active estate: the record `--db` selected is
/// the install catalog's active record (MOOTX01_CLI_SPEC § 5.17).
///
/// The catalog's selection (`open_selecting`) already resolves a path whose
/// canonical `<dir>/<name>/` is a registered estate's directory to that registered
/// record. So `--db <active name>` and `--db <path of the active estate>` both
/// select the active record and are serves of the active estate, while another
/// registered estate or a transient path is not.
pub fn serves_active_estate(selected: &EstateRecord, install: &EstateCatalog) -> bool {
    selected == install.active()
}
