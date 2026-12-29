use super::*;

/// Read a new password for `tier` through `reader`: a non-empty entry,
/// typed twice, matching. Refusals describe the problem; the caller says
/// what was left untouched.
pub(super) fn read_new_password(tier: SensitivityTier, reader: PasswordReader<'_>) -> Result<String, String> {
    let word = tier_word(tier);
    let first = reader(&format!("New {word}-tier password: "))
        .map_err(|e| format!("could not read the {word}-tier password: {e}"))?;
    if first.is_empty() {
        return Err(format!("the {word}-tier password must not be empty"));
    }
    let second = reader(&format!("Repeat the {word}-tier password: "))
        .map_err(|e| format!("could not read the {word}-tier password: {e}"))?;
    if first != second {
        return Err(format!("the two {word}-tier entries did not match"));
    }
    Ok(first)
}
