use std::path::Path;

/// Verify `directory` against the install record at its root, when it has one
/// (`InstalledModelPackage::verify`): exactly the listed files, each of its
/// pinned size (checked before it is read) and sha256. A directory without a
/// record is a hand-set package and is not checked here; the manager still
/// verifies its descriptor before and after load.
pub fn verify_installed_record(directory:&Path)->Result<(),String> {
    match model_runtime_kit::InstalledModelPackage::read(directory)? {
        Some(record) => record.verify(directory),
        None => Ok(()),
    }
}
