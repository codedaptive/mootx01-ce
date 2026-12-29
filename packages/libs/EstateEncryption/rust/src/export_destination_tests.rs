//! Destination guards in `export_encrypted_copy` (contract vectors V1-V10, V14, V15).
//!
//! A destination that names the source is refused with the same-file attach error.
//! That covers the same path, a symbolic link to it, a hard link to it, a dot-segment
//! spelling of it, and the source's own `-wal`, `-shm` or `-journal` named by path,
//! whether or not those siblings exist. A destination with anything already at its
//! path or at one of its `-wal`, `-shm` or `-journal` siblings (a file of any content,
//! a directory, a dangling symbolic link) is refused with the already-exists attach
//! error. A destination whose path cannot be checked, such as a path under a regular
//! file, is refused with the could-not-be-checked attach error. A refusal creates
//! nothing and removes nothing: every byte and every directory entry stays as it
//! was. A destination the call itself created is removed when a later step fails,
//! together with each sibling that was absent when it was created. One refusal
//! comes after the create: on a case-insensitive volume a case variant of an
//! ABSENT source sibling passes the spelling comparison, and the device and inode
//! check right after the create catches it, removes the file just created and
//! refuses with the same-file error. That test probes the volume and returns early
//! when it is case-sensitive.
//!
//! Each test works in its own scratch directory under the system temp dir and
//! removes it on drop, so a failing assertion leaves nothing behind. No test
//! touches a real estate path.
//!
//! The vectors are split by behaviour into the modules below; the key, the fixtures and the
//! checks they share are in `support`.

mod support;

mod case_variant_sibling;
mod existing_destination;
mod failed_export_cleanup;
mod same_file_destination;
mod step_order;
mod unwritable_destination;
