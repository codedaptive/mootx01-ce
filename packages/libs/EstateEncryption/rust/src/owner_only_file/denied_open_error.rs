//! The decision on an `OwnerOnlyTarget::open` open the OS denied
//! (`ERROR_ACCESS_DENIED`): the rights it asks for (`READ_CONTROL`,
//! `WRITE_DAC`) are checked at open, so another account's entry, or a link
//! whose own list denies the user, fails there before anything is read. An
//! owner holds both by default; an OWNER RIGHTS entry that denies them still
//! refuses, and with no other refusal showing that is `Io`
//! (`PermissionDenied`). A
//! second, read-only open reads what it can; this applies the same checks in
//! the same order as `check_target_facts` to what it found. Plain matching,
//! so it is unit-tested on every platform; only Windows builds call it.

use super::denied_facts::DeniedFacts;
use super::owner_only_target_error::OwnerOnlyTargetError;
use super::redirected::redirected;
use super::require_persistent_acls_flag::require_persistent_acls_flag;
use std::io;

/// The first refusal the read `facts` show, in this order: a reparse point or
/// a final path other than the one named (`Redirected`), more than one hard
/// link (`Redirected`), a volume without access lists (`NoAccessLists`),
/// another account's owner (`NotOwnedByCurrentUser`). An unread volume or
/// owner is skipped. When no refusal shows, or `facts` is `None` (the
/// attributes, the link count or the final path could not be read), the
/// denied open's error `denied` as `Io`, unchanged.
pub(crate) fn denied_open_error(facts: Option<&DeniedFacts>, denied: io::Error) -> OwnerOnlyTargetError {
    let Some(facts) = facts else {
        return OwnerOnlyTargetError::Io(denied);
    };
    if redirected(facts.attributes, facts.named_path, facts.final_path) {
        return OwnerOnlyTargetError::Redirected;
    }
    if facts.number_of_links > 1 {
        return OwnerOnlyTargetError::Redirected;
    }
    if facts.volume_flags.is_some_and(|flags| require_persistent_acls_flag(flags).is_err()) {
        return OwnerOnlyTargetError::NoAccessLists;
    }
    if facts.owner_is_current_user == Some(false) {
        return OwnerOnlyTargetError::NotOwnedByCurrentUser;
    }
    OwnerOnlyTargetError::Io(denied)
}
