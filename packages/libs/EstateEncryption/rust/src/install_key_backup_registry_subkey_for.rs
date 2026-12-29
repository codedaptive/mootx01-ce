use crate::{escape_control_scalars, is_plain_backup_name, MigrationError, MigrationResult};

pub fn install_key_backup_registry_subkey_for(registry_segment: &str) -> MigrationResult<String> {
    if is_plain_backup_name(registry_segment) {
        return Ok(format!(r"Software\{registry_segment}\InstallKeyBackup"));
    }
    let shown = escape_control_scalars(registry_segment);
    Err(MigrationError::InstallKeyUnavailable {
        path: format!(r"Software\{shown}\InstallKeyBackup"),
        detail: format!(
            "the install key backup registry segment \"{shown}\" is not a single key name; \
             use a name that is not empty, \".\" or \"..\" and has no \"/\", \"\\\", \
             control or bidi characters"
        ),
    })
}
