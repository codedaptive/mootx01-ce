// codechi:test zit
use super::{read_bytes_if_present, ModelPackageReceiptError};

#[test]
fn read_bytes_if_present_answers_nothing_only_when_absent() {
    #[cfg(unix)]
    let dir = std::path::PathBuf::from("/tmp").join(format!("rcpt-{}", &uuid::Uuid::new_v4().to_string()[..8]));
    #[cfg(not(unix))]
    let dir = std::env::temp_dir().join(format!("model-receipt-present-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    #[cfg(unix)]
    let socket = dir.join("socket");
    #[cfg(unix)]
    let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    let present = dir.join("present");
    std::fs::write(&present, b"receipt bytes").unwrap();
    let cases = vec![
        (dir.join("absent"), Ok(None)),
        (present.clone(), Ok(Some(b"receipt bytes".to_vec()))),
    ];
    #[cfg(unix)]
    let cases = {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::{symlink, PermissionsExt};
        let mut cases = cases;
        let restricted = dir.join("restricted");
        std::fs::write(&restricted, b"receipt").unwrap();
        std::fs::set_permissions(&restricted, std::fs::Permissions::from_mode(0o000)).unwrap();
        let link = dir.join("link");
        symlink(&present, &link).unwrap();
        let oversized = dir.join("oversized");
        std::fs::write(&oversized, vec![b'x'; (super::MAXIMUM_BYTES + 1) as usize]).unwrap();
        let fifo = dir.join("fifo");
        let path = std::ffi::CString::new(fifo.as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0, "{}", std::io::Error::last_os_error());
        cases.extend([
            (present.join("export-receipt.json"), Ok(None)),
            (fifo, Err(ModelPackageReceiptError::Tampered("export receipt is not a regular file within the size bound".into()))),
            (link, Err(ModelPackageReceiptError::Tampered("export receipt is not a regular file within the size bound".into()))),
            (restricted, Err(ModelPackageReceiptError::Unavailable("export receipt could not be opened".into()))),
            (oversized, Err(ModelPackageReceiptError::Tampered("export receipt is not a regular file within the size bound".into()))),
            (socket, Err(ModelPackageReceiptError::Tampered("export receipt is not a regular file within the size bound".into()))),
        ]);
        cases
    };
    let results: Vec<_> = cases.iter().map(|(path, _)| read_bytes_if_present(path)).collect();
    #[cfg(unix)]
    std::fs::set_permissions(dir.join("restricted"), {
        use std::os::unix::fs::PermissionsExt;
        std::fs::Permissions::from_mode(0o600)
    }).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    for ((path, expected), actual) in cases.into_iter().zip(results) {
        assert_eq!(actual, expected, "{}", path.display());
    }
}
