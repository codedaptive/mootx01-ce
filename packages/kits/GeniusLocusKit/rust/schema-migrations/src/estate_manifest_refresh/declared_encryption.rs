use genius_locus_kit::estate_catalog::{EstateCatalogError, EstateManifestEncryption, EstateRecord};

use super::existing_manifest::existing_manifest;

pub fn declared_encryption(estate: &EstateRecord) -> Result<Option<EstateManifestEncryption>, EstateCatalogError> {
    existing_manifest(estate).map(|manifest| manifest.map(|m| m.encryption))
}
