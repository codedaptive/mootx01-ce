use super::*;

/// `db set-password <restricted|secret>`: set or change one tier's password
/// for this install. When the tier already has a password the current one is
/// required first; the new one is a non-empty entry typed twice. The other
/// tier is preserved. A corrupt sidecar is refused, never overwritten.
pub(super) fn set_password(tier: SensitivityTier, data_dir: &Path, reader: PasswordReader<'_>) -> Result<(), String> {
    let word = tier_word(tier);
    let path = sensitivity_hashes::hashes_path(data_dir);
    let mut hashes = sensitivity_hashes::load(data_dir).map_err(|e| {
        format!("cannot set the {word}-tier password: {e}. Nothing was changed; the file is {}.", path.display())
    })?;
    if hashes.tier(tier).is_some() {
        unlock_authority::verify_owner(tier, data_dir, |_| reader(&format!("Current {word}-tier password: ")))
            .map_err(|refusal| match refusal {
                OwnerAuthError::WrongPassword => {
                    format!("incorrect current {word}-tier password; nothing was changed.")
                }
                OwnerAuthError::NotConfigured(_) => {
                    format!("the {word}-tier password changed while this ran; nothing was changed. Run the command again.")
                }
                OwnerAuthError::Corrupt(why) | OwnerAuthError::Io(why) => {
                    format!("cannot set the {word}-tier password: {why}. Nothing was changed.")
                }
            })?;
    }
    let password = read_new_password(tier, reader).map_err(|e| format!("{e}; nothing was changed."))?;
    hashes.set_tier(tier, TierHash::for_password(&password).map_err(|e| format!("{e}; nothing was changed."))?);
    sensitivity_hashes::save(data_dir, &hashes)
        .map_err(|e| format!("could not save the {word}-tier password to {}: {e}", path.display()))?;
    println!("The {word}-tier password is set for this install.");
    Ok(())
}
