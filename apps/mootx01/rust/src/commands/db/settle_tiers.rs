use super::*;

/// Decide the tier passwords for `db create`, prompting through the reader
/// when there is one. It writes nothing, so a refused entry (empty, mismatched)
/// or a corrupt sidecar leaves the password file as it was.
pub(super) fn settle_tiers(data_dir: &Path, entry: TierEntry<'_>) -> Result<TierPlan, String> {
    if let TierEntry::Sealed = entry {
        return Ok(TierPlan {
            to_save: None,
            notice: Some(format!(
                "--no-sensitive-tiers: no tier password was set. A tier with no password stays sealed until you run `{SET_PASSWORD_HINT}`."
            )),
        });
    }
    // A corrupt sidecar is refused rather than read as "no passwords": a
    // prompt here would otherwise overwrite tiers the owner already set.
    let mut hashes = sensitivity_hashes::load(data_dir)
        .map_err(|e| format!("{e}; nothing was created. Pass --no-sensitive-tiers to create the estate without touching it."))?;
    let unset: Vec<SensitivityTier> = [SensitivityTier::Restricted, SensitivityTier::Secret]
        .into_iter()
        .filter(|tier| hashes.tier(*tier).is_none())
        .collect();
    if unset.is_empty() {
        return Ok(TierPlan { to_save: None, notice: None });
    }
    match entry {
        TierEntry::Sealed => unreachable!("returned above"),
        TierEntry::NotTerminal => {
            let names: Vec<&str> = unset.iter().map(|t| tier_word(*t)).collect();
            let verb = if names.len() == 1 { "tier stays" } else { "tiers stay" };
            Ok(TierPlan {
                to_save: None,
                notice: Some(format!(
                    "stdin is not a terminal, so no tier password was prompted for: the {} {verb} sealed until you run `{SET_PASSWORD_HINT}`.",
                    names.join(" and ")
                )),
            })
        }
        TierEntry::Prompt(reader) => {
            eprintln!(
                "Set this install's {} tier password now. Each tier is opened by its own password, and the secret one also authorises `mootx01 db delete`. To leave tiers sealed instead, pass --no-sensitive-tiers.",
                unset.iter().map(|t| tier_word(*t)).collect::<Vec<_>>().join(" and ")
            );
            for tier in unset {
                let password = read_new_password(tier, reader).map_err(|e| format!("{e}; nothing was created."))?;
                hashes.set_tier(tier, TierHash::for_password(&password).map_err(|e| format!("{e}; nothing was created."))?);
            }
            Ok(TierPlan { to_save: Some(hashes), notice: None })
        }
    }
}
