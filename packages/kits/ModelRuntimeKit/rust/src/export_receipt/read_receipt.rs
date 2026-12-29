use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::Path;
use super::read_failure::ReadFailure;
use super::{ModelPackageReceiptError, MAXIMUM_BYTES};

pub(super) fn read_receipt(path: &Path) -> Result<Vec<u8>, ReadFailure> {
    let file = open_receipt(path)?;
    let metadata = file.metadata().map_err(|_| unreadable())?;
    if !metadata.is_file() || metadata.len() > MAXIMUM_BYTES {
        return Err(bounded());
    }
    let mut bytes = Vec::new();
    file.take(MAXIMUM_BYTES + 1).read_to_end(&mut bytes).map_err(|_| unreadable())?;
    if bytes.len() as u64 > MAXIMUM_BYTES {
        return Err(bounded());
    }
    Ok(bytes)
}

#[cfg(unix)]
fn open_receipt(path: &Path) -> Result<File, ReadFailure> {
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path)
        .map_err(|error| match error.raw_os_error() {
            Some(libc::ELOOP) => bounded(),
            Some(libc::ENOTDIR) => ReadFailure::Absent,
            _ => match std::fs::symlink_metadata(path) {
                Ok(metadata) if !metadata.file_type().is_file() => bounded(),
                _ => open_failure(&error),
            },
        })
}

#[cfg(not(unix))]
fn open_receipt(path: &Path) -> Result<File, ReadFailure> {
    let file_type = std::fs::symlink_metadata(path).map_err(|error| open_failure(&error))?.file_type();
    if file_type.is_symlink() || !file_type.is_file() {
        return Err(bounded());
    }
    File::open(path).map_err(|error| open_failure(&error))
}

fn open_failure(error: &std::io::Error) -> ReadFailure {
    match error.kind() {
        ErrorKind::NotFound => ReadFailure::Absent,
        _ => ReadFailure::Refused(ModelPackageReceiptError::Unavailable("export receipt could not be opened".into())),
    }
}

fn bounded() -> ReadFailure {
    ReadFailure::Refused(ModelPackageReceiptError::Tampered(
        "export receipt is not a regular file within the size bound".into()))
}

fn unreadable() -> ReadFailure {
    ReadFailure::Refused(ModelPackageReceiptError::Unavailable("export receipt could not be read".into()))
}
