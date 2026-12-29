//! commands/required_models/repository.rs — the repository slug the release assets come from.

use super::Edition;

/// The repository slug the required-model release assets come from:
/// `override_repo` (`MOOTX01_REPO`, the override install.sh and the Swift port
/// honor) when set and non-empty, else `edition`'s model repository. Only the
/// required-model fetch reads it; the binary self-upgrade keeps
/// `core::release::REPO`. The list's sha256 pins decide what is accepted from
/// either repository.
pub fn repository(override_repo: Option<&str>, edition: Edition) -> String {
    override_repo.filter(|v| !v.is_empty()).map(str::to_string)
        .unwrap_or_else(|| edition.models_repository().to_string())
}
