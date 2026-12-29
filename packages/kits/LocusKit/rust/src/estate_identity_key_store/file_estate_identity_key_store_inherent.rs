use super::store_error::store_error;
use super::FileEstateIdentityKeyStore;
use crate::estate_types::EstateError;
use std::fs;
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;
use uuid::Uuid;

impl FileEstateIdentityKeyStore {
    /// Use the host's identity folder. Construction performs no filesystem I/O.
    pub fn new(identity_folder: PathBuf) -> Self {
        Self {
            identity_folder,
            #[cfg(test)]
            test_before_write: None,
            #[cfg(test)]
            test_after_link: None,
        }
    }

    /// TEST-ONLY: observe the created file or inject a write failure before filling it.
    #[cfg(test)]
    pub(crate) fn set_test_before_write(
        &mut self,
        hook: impl Fn(&Path) -> std::io::Result<()> + Send + Sync + 'static,
    ) {
        self.test_before_write = Some(Box::new(hook));
    }

    /// TEST-ONLY: inject an unlink error after a successful link; real temp removal still runs.
    #[cfg(test)]
    pub(crate) fn set_test_after_link(
        &mut self,
        hook: impl Fn(&Path) -> std::io::Result<()> + Send + Sync + 'static,
    ) {
        self.test_after_link = Some(Box::new(hook));
    }

    pub(super) fn key_path(&self, estate_id: Uuid) -> PathBuf {
        self.identity_folder.join(format!("{estate_id}.key"))
    }

    /// Inspect without following a link. Loads and deletes never create a folder.
    pub(super) fn check_folder(&self) -> Result<bool, EstateError> {
        let folder = &self.identity_folder;
        let meta = match fs::symlink_metadata(folder) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(store_error(folder, format!("inspect identity folder: {e}"))),
        };
        if !meta.file_type().is_dir() {
            return Err(store_error(folder, "identity folder is not a directory; links are not followed"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = meta.permissions().mode() & 0o777;
            if mode & 0o077 != 0 {
                return Err(store_error(folder, format!(
                    "identity folder has mode {mode:03o}; run `chmod 700 {}`",
                    folder.display()
                )));
            }
        }
        Ok(true)
    }

    pub(super) fn ensure_folder(&self) -> Result<(), EstateError> {
        if self.check_folder()? {
            return Ok(());
        }
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = fs::DirBuilder::new();
            builder.mode(0o700);
            builder
        };
        #[cfg(not(unix))]
        let builder = fs::DirBuilder::new();
        // Only the leaf is created. An absent parent is an error. A concurrent
        // creator is not adopted or chmodded without first passing the checks.
        match builder.create(&self.identity_folder) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                return if self.check_folder()? {
                    Ok(())
                } else {
                    Err(store_error(&self.identity_folder, "identity folder disappeared during creation"))
                };
            }
            Err(e) => return Err(store_error(&self.identity_folder, format!("create identity folder: {e}"))),
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&self.identity_folder, fs::Permissions::from_mode(0o700))
                .map_err(|e| store_error(&self.identity_folder, format!("chmod 700 identity folder: {e}")))?;
        }
        Ok(())
    }
}
