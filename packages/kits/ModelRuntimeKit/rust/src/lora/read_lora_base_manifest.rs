use std::path::Path;
use crate::InstalledModelPackage;
use super::{LoraBaseManifest, LoraRefusal};

const FILE_NAME: &str = "base-manifest.json";

pub fn read_lora_base_manifest(dir: &Path) -> Result<LoraBaseManifest, LoraRefusal> {
    let malformed = |reason: String| LoraRefusal::MalformedBaseManifest { reason };
    let invalid = |error: String| malformed(format!("install record: {error}"));
    if let Some(record) = InstalledModelPackage::read(dir).map_err(invalid)? {
        record.verify(dir).map_err(invalid)?;
        if record.files.iter().all(|file| file.path != FILE_NAME) {
            return Err(malformed("base-manifest.json is not listed in the install record".into()));
        }
    }
    let bytes = std::fs::read(dir.join(FILE_NAME)).map_err(|error| malformed(format!("{FILE_NAME} is unreadable: {error}")))?;
    LoraBaseManifest::from_slice(&bytes)
}
