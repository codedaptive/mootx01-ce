//! `FDC_RECALCED_DATA_VERSION_META_KEY`: the estate-wide FDC reclassification floor key.

/// Estate-wide floor: after a successful full FDC reclassification apply,
/// this key records the composite classifier/artifact version against which
/// every active stored anchor has been checked.
// pub(crate) so the v2 estate-diagnostics provider and data-mobility lower
// can read and stamp the same key without duplication.
pub(crate) const FDC_RECALCED_DATA_VERSION_META_KEY: &str = "aria.fdc.recalced_data_version";
