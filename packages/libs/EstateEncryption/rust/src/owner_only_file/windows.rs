//! The Win32 side of the owner-only forms, one concern per file: the
//! declarations (`ffi`, and `ffi_security` for the security-information
//! calls), the helpers every call site shares (`helpers`), the process user's
//! SID and the descriptor built from it (`user_sid`), the volume check and
//! flags query (`volume`), the file and folder creates (`create_file`,
//! `create_dir`), the existing-folder check (`check_dir`), the registry
//! subkey's security attributes (`owner_only_attributes`), the public
//! existing-entry form (`owner_only_target`) with its one open
//! (`open_no_follow`) and the facts it reads from that handle (`handle_facts`),
//! and the two public `HKEY_CURRENT_USER` key operations: the owner check
//! (`current_user_key_owned_by_current_user`) and the owner-only restrict
//! (`restrict_current_user_key_to_owner`) with its one no-follow key open
//! (`open_registry_key`).
//! The calls are declared by hand because the crate takes no Windows bindings
//! crate (K-10). Every call is FFI, hence `unsafe`; each block says why it is
//! sound.
//!
//! These lines are type-checked from a Mac (`make check-windows`), never
//! linked or run here: only a Windows run proves them.

mod check_dir;
mod create_dir;
mod create_file;
mod current_user_key_owned_by_current_user;
mod ffi;
mod ffi_security;
mod handle_facts;
mod helpers;
mod open_no_follow;
mod open_registry_key;
mod owner_only_attributes;
mod owner_only_target;
mod restrict_current_user_key_to_owner;
mod user_sid;
mod volume;

pub(crate) use check_dir::dir_is_owner_only;
pub(crate) use create_dir::create_dir_with_owner_only_list;
pub(crate) use create_file::create_file_with_owner_only_list;
pub use current_user_key_owned_by_current_user::current_user_key_owned_by_current_user;
pub(crate) use owner_only_attributes::OwnerOnlyAttributes;
pub use owner_only_target::OwnerOnlyTarget;
pub use restrict_current_user_key_to_owner::restrict_current_user_key_to_owner;
pub(crate) use volume::require_persistent_acls;
