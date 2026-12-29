//! The decisions of `OwnerOnlyTarget::open` on the facts read from the one
//! handle: plain arithmetic and comparison, so they are unit-tested on every
//! platform; only Windows builds read the facts.

use super::owner_only_target_error::OwnerOnlyTargetError;
use super::redirected::redirected;
use super::require_persistent_acls_flag::require_persistent_acls_flag;

/// What the open handle says about its entry. The paths are UTF-16 with no
/// trailing NUL.
pub(crate) struct TargetFacts<'a> {
    /// The handle's file attributes.
    pub(crate) attributes: u32,
    /// The entry's hard-link count.
    pub(crate) number_of_links: u32,
    /// The path the caller named, in the form `long_path_form` gives.
    pub(crate) named_path: &'a [u16],
    /// The path the handle reports (`GetFinalPathNameByHandleW`).
    pub(crate) final_path: &'a [u16],
    /// Whether the entry's owner is the user this process runs as.
    pub(crate) owner_is_current_user: bool,
    /// The file-system flags of the entry's volume.
    pub(crate) volume_flags: u32,
}

/// Ok if the entry can be made owner-only; otherwise the first refusal, in
/// this order: a reparse point or a final path other than the one named
/// (`Redirected`), more than one hard link, so the entry is reached through a
/// name other than its only one and a restrict would narrow a file kept
/// elsewhere (`Redirected`), a volume without access lists (`NoAccessLists`), another
/// account's owner (`NotOwnedByCurrentUser`). The volume comes before the
/// owner because FAT and exFAT keep no owners: there the volume names the
/// cause. A denied open applies the same order (`denied_open_error`).
pub(crate) fn check_target_facts(facts: &TargetFacts) -> Result<(), OwnerOnlyTargetError> {
    if redirected(facts.attributes, facts.named_path, facts.final_path) {
        return Err(OwnerOnlyTargetError::Redirected);
    }
    if facts.number_of_links > 1 {
        return Err(OwnerOnlyTargetError::Redirected);
    }
    if require_persistent_acls_flag(facts.volume_flags).is_err() {
        return Err(OwnerOnlyTargetError::NoAccessLists);
    }
    if !facts.owner_is_current_user {
        return Err(OwnerOnlyTargetError::NotOwnedByCurrentUser);
    }
    Ok(())
}
