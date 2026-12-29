//! commands/serve/check_mount_name.rs — `check_mount_name`, § 5.17 refusal 3 for one `--mount` value, with its two refusal lines.

use genius_locus_kit::{EstateCatalog, EstateSelector};

/// § 5.17 refusal 3, a path where a registered name belongs.
fn refuse_mount_selector(value: &str) -> String {
    format!("mootx01 serve fatal: `--mount` takes a registered name: '{value}'.")
}

/// § 5.17 refusal 3, a name the install catalog does not register.
fn refuse_mount_unregistered(name: &str) -> String {
    format!("mootx01 serve fatal: no estate named '{name}' is registered. Run `mootx01 db list`.")
}

/// § 5.17 refusal 3 for one `--mount` value. It must be a registered name of the
/// install catalog, which is consulted even when `--db` selects another estate.
/// A path selector is refused as a path. A value that does not parse as a name,
/// or that the catalog does not register, is refused as unregistered. A value that
/// passes gives its parsed name: the selector drops a trailing separator, so `lab/`
/// gives `lab`, and the caller carries that name, not the value.
pub(super) fn check_mount_name(install: &EstateCatalog, value: &str) -> Result<String, String> {
    let Ok(selector) = EstateSelector::parse(value) else {
        return Err(refuse_mount_unregistered(value));
    };
    if selector.path.is_some() {
        return Err(refuse_mount_selector(value));
    }
    if install.record_named(&selector.name).is_none() {
        return Err(refuse_mount_unregistered(&selector.name));
    }
    Ok(selector.name)
}
