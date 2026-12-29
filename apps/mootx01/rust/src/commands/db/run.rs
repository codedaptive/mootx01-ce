use super::*;

pub fn run(cmd: DbCommand) -> ExitCode {
    let now_millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    // The tier-password sidecar lives in the configuration directory, the
    // same place `mootx01 unlock` reads it from.
    let data_dir = EstateCatalog::configuration_directory();
    let mut terminal_reader = unlock_authority::read_password_line;
    let result = match cmd {
        DbCommand::Create { value, no_encrypt, no_sensitive_tiers } => {
            let tiers = if no_sensitive_tiers {
                TierEntry::Sealed
            } else if io::stdin().is_terminal() {
                TierEntry::Prompt(&mut terminal_reader)
            } else {
                TierEntry::NotTerminal
            };
            create(&value, no_encrypt, now_millis, &data_dir, platform_backup, tiers, &mut io::stderr())
        }
        DbCommand::Register { value } => register(&value),
        DbCommand::Unregister { name } => unregister(&name),
        DbCommand::List => list(),
        DbCommand::Open { name } => open(&name),
        DbCommand::Mount { name } => mount(&name),
        DbCommand::Unmount { name } => unmount(&name),
        DbCommand::Delete { name, yes } => platform_backup().and_then(|backup| {
            let identity_folder = EstateCatalog::configuration_directory()
                .join(moot_product_identity::storage::IDENTITY_FOLDER);
            delete(&name, yes, &data_dir, &backup, &identity_folder, now_millis, unlock_authority::read_password_line, confirm_on_stdin, &mut io::stdout(), &mut io::stderr())
        }),
        DbCommand::SetPassword { tier } => set_password(tier, &data_dir, &mut terminal_reader),
    };
    match result {
        Ok(()) => ExitCode::from(exit::OK),
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(exit::FAILURE)
        }
    }
}

/// The install-key backup location for this install: the platform default.
/// `db delete` resolves it up front, before any file is touched:
/// `remove_install_key` checks the backup record even when the estate is
/// plaintext and has no key, so without a location the record cannot be
/// checked and the delete refuses rather than remove files it cannot finish.
/// `db create` resolves it only for an encrypted estate, where a key is
/// provided; a plaintext estate never needs it.
fn platform_backup() -> Result<InstallKeyBackup, String> {
    InstallKeyBackup::platform_default().map_err(|e| e.to_string())
}
