use genius_locus_kit::estate_catalog::{EstateCatalog, EstateManifestEncryption};

use super::{NewEstatePosture, NewEstatePostureSource};

impl NewEstatePostureSource {
    pub fn resolve(self) -> NewEstatePosture {
        match self {
            NewEstatePostureSource::Encrypted => NewEstatePosture::Encrypted,
            NewEstatePostureSource::DefaultEstate => {
                let Ok(catalog) = EstateCatalog::load() else {
                    return NewEstatePosture::Encrypted;
                };
                let Some(record) = catalog.record_named(EstateCatalog::DEFAULT_NAME) else {
                    return NewEstatePosture::Encrypted;
                };
                match EstateCatalog::read_manifest(record).map(|manifest| manifest.encryption) {
                    Ok(EstateManifestEncryption::Plaintext) => NewEstatePosture::Plaintext,
                    Ok(EstateManifestEncryption::Off) => NewEstatePosture::Off,
                    Ok(EstateManifestEncryption::Encrypted) | Err(_) => NewEstatePosture::Encrypted,
                }
            }
        }
    }
}
