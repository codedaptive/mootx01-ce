use crate::{
    check_backup_folder_name, escape_control_scalars, InstallKeyBackup, MigrationError,
    MigrationResult,
};
use std::path::PathBuf;

#[cfg(not(windows))]
pub fn platform_default_from_home_in_folder(
    home: Option<std::ffi::OsString>,
    folder_name: &str,
) -> MigrationResult<InstallKeyBackup> {
    check_backup_folder_name(folder_name)?;
    let home = match home {
        Some(home) if !home.is_empty() => PathBuf::from(home),
        _ => {
            return Err(MigrationError::InstallKeyUnavailable {
                path: format!("$HOME/{folder_name}"),
                detail: "HOME is not set, so there is no place to keep the install key \
                         backup; set HOME to your home directory and start again"
                    .to_string(),
            })
        }
    };
    if !home.is_absolute() {
        return Err(MigrationError::InstallKeyUnavailable {
            path: format!("$HOME/{folder_name}"),
            detail: format!(
                "HOME is \"{}\", which is not an absolute path, so the install key backup \
                 folder would depend on the current directory; set HOME to your home \
                 directory and start again",
                escape_control_scalars(&home.to_string_lossy())
            ),
        });
    }
    Ok(InstallKeyBackup::Directory(home.join(folder_name)))
}
