use crate::InstalledModelPackage;

pub(crate) fn installed_file_bytes(package: &InstalledModelPackage) -> i64 {
    package.files.iter().fold(0, |sum: i64, file| sum.saturating_add(file.bytes))
}
