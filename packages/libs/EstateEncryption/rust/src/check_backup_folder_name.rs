use crate::{escape_control_scalars, is_plain_backup_name, MigrationError, MigrationResult};

pub(crate) fn check_backup_folder_name(folder_name: &str) -> MigrationResult<()> {
    if is_plain_backup_name(folder_name) {
        return Ok(());
    }
    let shown = escape_control_scalars(folder_name);
    Err(MigrationError::InstallKeyUnavailable {
        path: format!("$HOME/{shown}"),
        detail: format!(
            "the install key backup folder name \"{shown}\" is not a single folder name; \
             use a name that is not empty, \".\" or \"..\" and has no \"/\", \"\\\", \
             control or bidi characters"
        ),
    })
}
