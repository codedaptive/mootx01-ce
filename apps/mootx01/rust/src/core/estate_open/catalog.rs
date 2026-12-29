//! `catalog`: open the estate catalog, running the Windows base-directory adoption first.

use genius_locus_kit::EstateCatalog;

// ---------------------------------------------------------------------------
// The funnel
// ---------------------------------------------------------------------------

/// Open the estate catalog, running the Windows base-directory adoption first.
///
/// - `selecting`: a registered estate name or `<dir>/<name>` path for a
///   transient estate. `None` opens the active estate.
///
/// Returns `Err(message)` when the adoption capsule refuses (two colliding
/// copies) or when `EstateCatalog::open*` fails. The message is ready to
/// print.
pub fn catalog(selecting: Option<&str>) -> Result<EstateCatalog, String> {
    // step (a): Windows base-directory adoption.
    crate::core::estate_adoption::adopt_before_catalog_open()?;
    // step (b): open the catalog.
    match selecting {
        Some(value) => {
            EstateCatalog::open_selecting(value).map_err(|e| format!("mootx01: {e}"))
        }
        None => EstateCatalog::open().map_err(|e| format!("mootx01: {e}")),
    }
}
