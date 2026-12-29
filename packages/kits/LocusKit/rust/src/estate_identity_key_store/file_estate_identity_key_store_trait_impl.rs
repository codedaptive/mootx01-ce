// One trait impl (EstateIdentityKeyStore for FileEstateIdentityKeyStore) of 184 lines; a trait impl is one item and stays whole under the small-files conversion's no-logic-change rule.

#[cfg(unix)]
use super::open_flags;
use super::store_error::store_error;
use super::sync_folder::sync_folder;
use super::{EstateIdentityKeyStore, FileEstateIdentityKeyStore};
use crate::estate_types::EstateError;
use ed25519_dalek::SigningKey;
use getrandom::SysRng;
use rand_core::TryRng;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use uuid::Uuid;

impl EstateIdentityKeyStore for FileEstateIdentityKeyStore {
    fn load_private_key(&self, estate_id: Uuid) -> Result<Option<SigningKey>, EstateError> {
        if !self.check_folder()? {
            return Ok(None);
        }
        let path = self.key_path(estate_id);
        let before = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(store_error(&path, format!("inspect: {e}"))),
        };
        if !before.file_type().is_file() {
            return Err(store_error(&path, "identity key is not a regular file; links are not followed"));
        }
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            // std also supplies O_CLOEXEC on Unix. O_NONBLOCK prevents a FIFO
            // substituted after lstat from blocking the open.
            options.custom_flags(open_flags::O_NOFOLLOW | open_flags::O_NONBLOCK);
        }
        let mut file = match options.open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(store_error(&path, format!("open: {e}"))),
        };
        let opened = file.metadata().map_err(|e| store_error(&path, format!("fstat: {e}")))?;
        let named = fs::symlink_metadata(&path).map_err(|e| store_error(&path, format!("inspect opened entry: {e}")))?;
        let same_entry = opened.file_type().is_file() && named.file_type().is_file();
        #[cfg(unix)]
        let same_entry = {
            use std::os::unix::fs::MetadataExt;
            same_entry && before.dev() == opened.dev() && before.ino() == opened.ino()
                && named.dev() == opened.dev() && named.ino() == opened.ino()
        };
        if !same_entry {
            return Err(store_error(&path, "the entry changed while it was opened; links are not followed"));
        }
        if opened.len() != 32 {
            return Err(store_error(&path, "identity key must contain exactly 32 bytes"));
        }
        let mut seed = [0u8; 32];
        let mut extra = [0u8; 1];
        let result = (|| {
            file.read_exact(&mut seed).map_err(|e| store_error(&path, format!("read: {e}")))?;
            if file.read(&mut extra).map_err(|e| store_error(&path, format!("read: {e}")))? != 0 {
                return Err(store_error(&path, "identity key must contain exactly 32 bytes"));
            }
            Ok(Some(SigningKey::from_bytes(&seed)))
        })();
        // The returned SigningKey zeroizes on drop (dalek's default feature).
        // Clear our raw buffers on success and on every read-error path.
        seed.fill(0);
        extra.fill(0);
        std::hint::black_box(&seed);
        std::hint::black_box(&extra);
        result
    }

    fn store_private_key(&self, key: &SigningKey, estate_id: Uuid) -> Result<(), EstateError> {
        self.ensure_folder()?;
        let path = self.key_path(estate_id);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut attempts_left = 8;
        let (temp_path, mut file) = loop {
            let mut random = [0u8; 8];
            SysRng.try_fill_bytes(&mut random)
                .map_err(|e| store_error(&path, format!("random staging name: {e}")))?;
            let temp_path = self.identity_folder.join(format!(
                ".{estate_id}.key.{:016x}.tmp", u64::from_be_bytes(random)
            ));
            match options.open(&temp_path) {
                Ok(file) => break (temp_path, file),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && attempts_left > 1 => {
                    attempts_left -= 1;
                }
                Err(e) => return Err(store_error(&temp_path, format!("create staging temp: {e}"))),
            }
        };
        let published = (|| {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                file.set_permissions(fs::Permissions::from_mode(0o600))
                    .map_err(|e| store_error(&temp_path, format!("fchmod 600: {e}")))?;
            }
            #[cfg(test)]
            if let Some(hook) = &self.test_before_write {
                hook(&temp_path).map_err(|e| store_error(&temp_path, format!("write: {e}")))?;
            }
            // Borrow the seed directly; do not create a raw to_bytes() copy.
            file.write_all(key.as_bytes())
                .map_err(|e| store_error(&temp_path, format!("write: {e}")))?;
            file.sync_all().map_err(|e| store_error(&temp_path, format!("fsync: {e}")))?;
            match fs::hard_link(&temp_path, &path) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    Err(EstateError::IdentityKeyExists { estate_id })
                }
                Err(e) => Err(store_error(&path, format!("publish identity key: {e}"))),
            }
        })();
        drop(file);
        #[cfg(test)]
        let after_link = if published.is_ok() {
            self.test_after_link.as_ref().map_or(Ok(()), |hook| hook(&temp_path))
        } else {
            Ok(())
        };
        // Always unlink our temp and sync the folder, even after a failed fill
        // or link. Never unlink the final name: it may belong to another opener.
        let removed = match fs::remove_file(&temp_path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(store_error(&temp_path, format!("delete staging temp: {e}"))),
        };
        #[cfg(test)]
        let removed = after_link
            .map_err(|e| store_error(&temp_path, format!("delete staging temp: {e}")))
            .and(removed);
        let synced = sync_folder(&self.identity_folder);
        published.and(removed).and(synced)
    }

    fn delete_private_key(&self, estate_id: Uuid) -> Result<(), EstateError> {
        if !self.check_folder()? {
            return Ok(());
        }
        let path = self.key_path(estate_id);
        let mut paths = Vec::new();
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_file() => paths.push(path.clone()),
            Ok(_) => return Err(store_error(&path, "identity key is not a regular file; links are not followed")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(store_error(&path, format!("inspect: {e}"))),
        }
        // Inspect every matching temp before deleting anything. An absent key
        // still needs this sweep: a crash may have happened before publication.
        let prefix = format!(".{estate_id}.key.");
        let entries = fs::read_dir(&self.identity_folder)
            .map_err(|e| store_error(&self.identity_folder, format!("list staging temps: {e}")))?;
        for entry in entries {
            let entry = entry.map_err(|e| store_error(&self.identity_folder, format!("list staging temps: {e}")))?;
            let name = entry.file_name();
            let suffix = name.to_str().and_then(|s| s.strip_prefix(&prefix))
                .and_then(|s| s.strip_suffix(".tmp"));
            let Some(suffix) = suffix else { continue };
            if suffix.len() != 16
                || !suffix.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                continue;
            }
            let temp = entry.path();
            match fs::symlink_metadata(&temp) {
                Ok(meta) if meta.file_type().is_file() => paths.push(temp),
                Ok(_) => return Err(store_error(&temp, "identity key staging temp is not a regular file; links are not followed")),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(store_error(&temp, format!("inspect staging temp: {e}"))),
            }
        }
        let deleted = (|| {
            for path in paths {
                match fs::remove_file(&path) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(store_error(&path, format!("delete: {e}"))),
                }
            }
            Ok(())
        })();
        let synced = sync_folder(&self.identity_folder);
        deleted.and(synced)
    }
}
