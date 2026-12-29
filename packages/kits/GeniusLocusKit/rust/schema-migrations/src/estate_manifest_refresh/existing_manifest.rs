use genius_locus_kit::estate_catalog::{EstateCatalog, EstateCatalogError, EstateManifest, EstateRecord};

pub(super) fn existing_manifest(estate: &EstateRecord) -> Result<Option<EstateManifest>, EstateCatalogError> {
    if !estate.manifest_path().exists() || EstateCatalog::manifest_is_empty(estate) {
        return Ok(None);
    }
    EstateCatalog::read_manifest(estate).map(Some)
}
