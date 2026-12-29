// settings/default_models_release_catalog.rs — the default release catalog URL.

/// The release catalog's URL when `models.release_catalog` is absent or
/// empty: the product repository, where model assets ship as `models-*`
/// pre-releases.
pub const DEFAULT_MODELS_RELEASE_CATALOG: &str =
    "https://github.com/codedaptive/mootx01-ce/releases/download/models-catalog/catalog.json";
