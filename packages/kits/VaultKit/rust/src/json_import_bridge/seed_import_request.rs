use genius_locus_kit::handle::EstateHandle;

/// The inputs to one windowed seed import, bundled so
/// `import_seed_windowed` takes one request rather than a long positional
/// list. `import_seed` fills it with the production `BULK_WINDOW`; tests set
/// a smaller `window_size` to exercise the multi-window path.
pub(crate) struct SeedImportRequest<'a> {
    /// Seed file path. Read only after the byte-ceiling check passes.
    pub(crate) seed_path: &'a std::path::Path,
    pub(crate) handle: &'a EstateHandle,
    pub(crate) default_wing: Option<&'a str>,
    /// Batch `now` (epoch ms), supplied by the caller.
    pub(crate) now: i64,
    pub(crate) progress: Option<&'a crate::vault_adapter::VaultProgress<'a>>,
    pub(crate) mode: genius_locus_kit::EncodeSpeed,
    /// Records per write window.
    pub(crate) window_size: usize,
}
