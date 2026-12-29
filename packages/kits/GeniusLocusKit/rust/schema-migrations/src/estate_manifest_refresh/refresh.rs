use genius_locus_kit::estate_catalog::{
    EstateCatalog, EstateCatalogError, EstateManifest, EstateManifestEncryption, EstateRecord,
};
use genius_locus_kit::estate_format::EstateFormatVersion;

use super::existing_manifest::existing_manifest;
use super::{composite_schema_version, iso8601_utc};

pub(crate) fn refresh(
    estate: &EstateRecord,
    format: EstateFormatVersion,
    encryption: EstateManifestEncryption,
    now_millis: i64,
) -> Result<bool, EstateCatalogError> {
    let existing = existing_manifest(estate)?;
    let created = existing
        .as_ref()
        .map(|m| m.created.clone())
        .unwrap_or_else(|| iso8601_utc(now_millis));
    let current = EstateManifest::new(
        estate.name.clone(),
        composite_schema_version(),
        format,
        encryption,
        created,
    );
    if existing.as_ref() == Some(&current) {
        return Ok(false);
    }
    EstateCatalog::write_manifest(&current, estate)?;
    Ok(true)
}
