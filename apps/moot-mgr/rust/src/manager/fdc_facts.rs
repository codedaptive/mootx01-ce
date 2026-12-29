/// The FDC facts the payload builders read: the heading label for a classification code,
/// whether the bundled FDC artifacts loaded, and their data version.
///
/// The seam exists so unit tests reach moot-mgr's payload code without building the
/// process-wide FDC bundle, which `lattice_lib::Fdc` loads on the first `label`,
/// `is_available` or `data_version` call. Production always uses `LatticeFdc`.
pub(crate) trait FdcFacts: Send + Sync {
    /// The FDC heading label for `code`; `None` when the frame has no such code or the
    /// bundle is unavailable.
    fn label(&self, code: &str) -> Option<String>;
    /// Whether the bundled FDC artifacts loaded.
    fn is_available(&self) -> bool;
    /// The bundled FDC signatures version.
    fn data_version(&self) -> String;
}
