//! The public form that makes an existing file or folder owner-only, on one
//! handle, in two phases.
//!
//! The calls are hand-declared FFI (`ffi`, `ffi_security`, K-10), hence
//! `unsafe`; each block says why it is sound.

use super::super::check_target_facts::{check_target_facts, TargetFacts};
use super::super::long_path_form::long_path_form;
use super::ffi_security::{
    GetSecurityDescriptorDacl, SetSecurityInfo, DACL_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION,
    SE_FILE_OBJECT,
};
use super::handle_facts::{owner_is_current_user, HandleFacts};
use super::helpers::{failed, LocalBuffer};
use super::open_no_follow::open_no_follow;
use super::user_sid::owner_only_descriptor;
use crate::OwnerOnlyTargetError;
use std::ffi::c_void;
use std::io;
use std::os::windows::ffi::OsStrExt as _;
use std::os::windows::io::{AsRawHandle as _, OwnedHandle};
use std::path::Path;
use std::ptr::null_mut;

const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0000_0010;

/// An existing file or folder the process user owns, opened and checked,
/// ready to be made owner-only: a protected access list with one entry
/// granting that user full access (the list the creates give). The owner is
/// left as it is: it is already the process user.
///
/// - **Two phases.** `open` every target first: a refusal there changes
///   nothing, so a caller with several targets restricts none unless all
///   open. Then `restrict` each.
/// - **One handle.** The checks and the restrict use the handle `open` made,
///   so a link swapped in at the path after `open` changes nothing.
/// - **Ownership.** An entry someone else owns is never restricted: `open`
///   refuses it, and `restrict` re-reads the owner on the handle just before
///   it writes and refuses (`NotOwnedByCurrentUser`, nothing set) if another
///   account took the entry between the phases. A window stays between that
///   re-read and the write: a few instructions, open only to an account the
///   user's own list granted `WRITE_OWNER` on the entry. `restrict` writes
///   the list only, never the owner: an owner holds `READ_CONTROL` and
///   `WRITE_DAC` by default, so writing the owner adds nothing.
/// - **Fail-closed refusals.** Some entries that are not attacks are refused
///   as `Redirected`: OneDrive and dedup placeholders (reparse points), paths
///   on mapped and subst drives (the handle reports the UNC or real path), a
///   name whose case differs outside ASCII, and any file with more than one
///   hard link (a hard link in the target folder to a file the user owns
///   elsewhere would otherwise pass, and the restrict would narrow that
///   shared file).
///
/// Windows only. (Rust only: the Swift port has no Windows target.)
pub struct OwnerOnlyTarget {
    handle: OwnedHandle,
    /// The owner-only descriptor, built in `open` so a failure to build it
    /// changes nothing.
    descriptor: LocalBuffer,
}

impl OwnerOnlyTarget {
    /// Phase 1: open the existing entry at `path` once, without following a
    /// link, and check it on that handle; build its descriptor. Nothing is
    /// changed.
    ///
    /// - `path` must be absolute, or `Io` (`InvalidInput`).
    /// - The handle has `READ_CONTROL` and `WRITE_DAC`, checked at open. An
    ///   owner holds both by default; an OWNER RIGHTS entry that denies them
    ///   still refuses, as `Io` (`PermissionDenied`).
    /// - Refusals, first failing wins: `Missing` (no entry, or a missing
    ///   folder on the way); `Redirected` (a reparse point, or the handle
    ///   reports a path other than the one named, which also catches a
    ///   junction in a middle component, or the entry has more than one hard
    ///   link); `NoAccessLists` (before the owner:
    ///   FAT and exFAT keep no owners); `NotOwnedByCurrentUser`. A call
    ///   failure is `Io`, reading "owner-only access list: <call> failed:
    ///   <os>".
    /// - When the open is denied, a second, no-follow, read-only open of the
    ///   same path (`READ_CONTROL | FILE_READ_ATTRIBUTES`, or
    ///   `FILE_READ_ATTRIBUTES` alone; nothing written) reads what it can and
    ///   applies the same refusals in the same order. When none shows (the
    ///   process user's own entry, or facts that cannot be read) the result
    ///   is the denied open's `Io` (`PermissionDenied`).
    pub fn open(path: &Path) -> Result<OwnerOnlyTarget, OwnerOnlyTargetError> {
        if !path.is_absolute() {
            return Err(OwnerOnlyTargetError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                "owner-only access list: the path is not absolute",
            )));
        }
        let handle = open_no_follow(path)?;
        let facts = HandleFacts::read(handle.as_raw_handle()).map_err(OwnerOnlyTargetError::Io)?;
        check_target_facts(&TargetFacts {
            attributes: facts.attributes,
            number_of_links: facts.number_of_links,
            named_path: &long_path_form(&path.as_os_str().encode_wide().collect::<Vec<u16>>()),
            final_path: &facts.final_path,
            owner_is_current_user: facts.owner_is_current_user,
            volume_flags: facts.volume_flags,
        })?;
        // A folder's entry is inherited by the children created in it.
        let ace_flags = if facts.attributes & FILE_ATTRIBUTE_DIRECTORY != 0 { "OICI" } else { "" };
        let descriptor = owner_only_descriptor("FA", ace_flags).map_err(OwnerOnlyTargetError::Io)?;
        Ok(OwnerOnlyTarget { handle, descriptor })
    }

    /// Phase 2: on the handle `open` made, re-read the owner, then set the
    /// protected owner-only list (`SetSecurityInfo`); the owner is not
    /// written. An owner that is no longer the process user is
    /// `NotOwnedByCurrentUser` and nothing is set. A call failure is `Io`,
    /// reading "owner-only access list: <call> failed: <os>".
    pub fn restrict(self) -> Result<(), OwnerOnlyTargetError> {
        let dacl = self.access_list().map_err(OwnerOnlyTargetError::Io)?;
        let handle = self.handle.as_raw_handle();
        if !owner_is_current_user(handle, SE_FILE_OBJECT).map_err(OwnerOnlyTargetError::Io)? {
            return Err(OwnerOnlyTargetError::NotOwnedByCurrentUser);
        }
        let information = DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION;
        // SAFETY: the handle is open with WRITE_DAC; `dacl` points into the
        // descriptor, live for the call; no owner, group or SACL is passed.
        let code = unsafe { SetSecurityInfo(handle, SE_FILE_OBJECT, information, null_mut(), null_mut(), dacl, null_mut()) };
        if code != 0 {
            // The call returns its Win32 error code; codes fit in an i32.
            return Err(OwnerOnlyTargetError::Io(failed("SetSecurityInfo", io::Error::from_raw_os_error(code as i32))));
        }
        Ok(())
    }

    /// The access list in the descriptor `open` built, pointing into it.
    fn access_list(&self) -> io::Result<*mut c_void> {
        let mut present = 0;
        let mut dacl = null_mut();
        let mut defaulted = 0;
        // SAFETY: `descriptor` is the live descriptor `open` built; every out
        // pointer is valid. `dacl` points into it.
        if unsafe { GetSecurityDescriptorDacl(self.descriptor.0, &mut present, &mut dacl, &mut defaulted) } == 0 {
            return Err(failed("GetSecurityDescriptorDacl", io::Error::last_os_error()));
        }
        // A missing or null list would grant everyone everything.
        if present == 0 || dacl.is_null() {
            return Err(io::Error::other("owner-only access list: the descriptor has no access list"));
        }
        Ok(dacl)
    }
}
