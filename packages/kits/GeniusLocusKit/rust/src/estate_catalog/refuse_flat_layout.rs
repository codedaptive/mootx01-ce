use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateCatalogNames;

pub(crate) fn refuse_flat_layout() -> Result<(), EstateCatalogError> {
    let flat = EstateCatalog::configuration_directory().join(EstateCatalogNames::DATABASE);
    if flat.exists() {
        return Err(EstateCatalogError::MigrationRequired { flat });
    }
    Ok(())
}
