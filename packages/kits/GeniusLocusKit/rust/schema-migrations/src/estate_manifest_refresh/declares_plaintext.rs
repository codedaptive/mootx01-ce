use genius_locus_kit::estate_catalog::{EstateCatalogError, EstateManifestEncryption, EstateRecord};

use super::declared_encryption::declared_encryption;

/// Whether the estate's manifest declares plaintext. False when there is no
/// manifest or it declares anything else. A manifest the catalog refuses
/// returns that refusal; it is not read as "not plaintext".
pub fn declares_plaintext(estate: &EstateRecord) -> Result<bool, EstateCatalogError> {
    declared_encryption(estate).map(|declared| declared == Some(EstateManifestEncryption::Plaintext))
}
