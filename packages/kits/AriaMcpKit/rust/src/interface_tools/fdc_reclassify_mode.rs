//! `FdcReclassifyMode`: which anchors an FDC reclassification repairs.

// pub(crate): the v2 data-mobility lower converts from V2FdcReclassifyMode
// (the v2 request type) to this enum before passing it to the shared helpers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FdcReclassifyMode {
    SuspectOnly,
    All,
}
