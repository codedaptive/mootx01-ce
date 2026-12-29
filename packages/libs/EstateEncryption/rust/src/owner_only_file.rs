//! Owner-only key files and folders (S-558 items 1-3, S-559 items 2-3, S-564):
//! mode 0600 (files) and 0700 (folders) on unix; on Windows an access list
//! naming only the process's user, given at creation with inheritance off; a
//! list that cannot be given fails the create. The registry backup subkey
//! takes the same list (S-570) through `OwnerOnlyAttributes`.
//!
//! Public: `create_new_owner_only`; on Windows `OwnerOnlyTarget` (open, then
//! restrict, on one handle; refusing with `OwnerOnlyTargetError`) and the
//! HKCU key pair `current_user_key_owned_by_current_user` and
//! `restrict_current_user_key_to_owner` (S-590). The pure decisions beside
//! them are tested on every host; the Windows calls, under `windows/`, are
//! declared by hand (no bindings crate, K-10), hence their `unsafe`.

use std::fs::File;
use std::io;
use std::path::Path;

#[cfg(any(windows, test))]
mod check_target_facts;
#[cfg(test)]
mod check_target_facts_tests;
mod create_new_owner_only;
#[cfg(any(windows, test))]
mod current_user_key;
#[cfg(any(windows, test))]
mod denied_facts;
#[cfg(any(windows, test))]
mod denied_open_error;
#[cfg(test)]
mod denied_open_error_tests;
#[cfg(any(windows, test))]
mod long_path_form;
#[cfg(test)]
mod long_path_form_tests;
#[cfg(any(windows, test))]
mod open_error;
#[cfg(test)]
mod open_error_tests;
#[cfg(any(windows, test))]
mod owner_only_sddl;
mod owner_only_target_error;
#[cfg(test)]
mod owner_only_target_error_tests;
#[cfg(any(windows, test))]
mod redirected;
#[cfg(test)]
mod redirected_tests;
#[cfg(any(windows, test))]
mod require_persistent_acls_flag;
#[cfg(test)]
mod require_persistent_acls_flag_tests;
#[cfg(windows)]
mod windows;

pub use create_new_owner_only::create_new_owner_only;
#[cfg(feature = "test-seams")]
pub use create_new_owner_only::create_new_owner_only_with;
pub use owner_only_target_error::OwnerOnlyTargetError;
#[cfg(windows)]
pub use windows::{current_user_key_owned_by_current_user, restrict_current_user_key_to_owner, OwnerOnlyTarget};
#[cfg(any(windows, test))]
pub(crate) use owner_only_sddl::owner_only_sddl;
#[cfg(windows)]
pub(crate) use windows::dir_is_owner_only;
#[cfg(windows)]
pub(crate) use windows::OwnerOnlyAttributes;

/// The refusal on a target with no owner-only form.
#[cfg(not(any(unix, windows)))]
fn no_owner_only_form() -> io::Error {
    io::Error::new(io::ErrorKind::Unsupported, "owner-only access list: no owner-only form for this platform")
}

/// Create `path` as a new file that is owner-only from creation, before the
/// pin: an entry of any kind already at the name fails the create
/// (`AlreadyExists` for a taken name) and is never followed. On unix the open
/// is `O_CREAT|O_EXCL|O_NOFOLLOW` with mode 0600 (std adds `O_CLOEXEC`), which
/// the umask can narrow and `pin_owner_only` then pins; on Windows it is
/// `create_file_with_owner_only_list`, and the pin then checks that the
/// file's volume keeps access lists. Other targets refuse and create nothing.
pub(crate) fn create_new_unpinned(path: &Path) -> io::Result<File> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .custom_flags(crate::open_flags::O_NOFOLLOW)
            .open(path)
    }
    #[cfg(windows)]
    {
        windows::create_file_with_owner_only_list(path)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(no_owner_only_form())
    }
}

/// Make `file` owner-only, or fail. On unix the mode is pinned to exactly 0600
/// (fchmod), since the umask can only clear bits from the mode given at open.
/// On Windows this is a check: the owner-only list itself is given at creation
/// (`create_new_unpinned`), and here the file's volume is confirmed to keep
/// access lists, so a list cannot have been silently dropped. Other targets
/// have no owner-only form and fail closed. Public only under test-seams,
/// for tests.
pub fn pin_owner_only(file: &File) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle as _;
        windows::require_persistent_acls(file.as_raw_handle())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = file;
        Err(no_owner_only_form())
    }
}

/// Create `path` as a new folder (not recursive: an entry already at the name
/// fails the create), owner-only from creation where the platform allows it.
/// On unix the mode is 0700, which the umask can narrow, so the caller pins it
/// with `chmod 700`; on Windows it is `create_dir_with_owner_only_list`. Other
/// targets create a plain folder: no key file can be written in it there,
/// since `pin_owner_only` refuses.
pub(crate) fn create_owner_only_dir(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        std::fs::DirBuilder::new().mode(0o700).create(path)
    }
    #[cfg(windows)]
    {
        windows::create_dir_with_owner_only_list(path)
    }
    #[cfg(not(any(unix, windows)))]
    {
        std::fs::DirBuilder::new().create(path)
    }
}
