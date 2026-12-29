//! The pre-encryption orphan guard (ruling R-93; contract vectors T1 to T22, B1 to B11 and
//! B13 to B15, plus the Rust-only B12).
//!
//! When `<estate>.pre-encryption` exists and the canonical estate file does not,
//! opening that estate refuses with `MigrationError::PreEncryptionOrphan`, which
//! names the `.pre-encryption` file as the recovery file. The check is read-only:
//! nothing is created at the canonical path, and nothing is renamed or removed.
//!
//! The check `stat`s the canonical path first. `stat` follows symbolic links, so the
//! canonical name counts as absent in two cases: a NotFound answer, which includes a
//! dangling link (its target is missing), and a followed regular file of length zero,
//! which holds no estate bytes (R-93 ruling 1). Both go on to the second probe. Any
//! other result means the estate is not missing, so the check passes: a non-empty file,
//! a directory, a FIFO, a link to any of those, or a link loop. An error other than
//! NotFound on the canonical path passes too, because the canonical entry is not proven
//! absent.
//!
//! The second probe is an `lstat` of the aside (`<canonical>.pre-encryption`). It does
//! not follow links, so a link at the aside is an entry. Only a NotFound answer passes.
//! Any entry there, a dangling link included, refuses, and so does an error other than
//! NotFound, because an entry may be there.
//!
//! T5 to T9 pin the aside and canonical-error rules. T6 and T15 pin the dangling-link and
//! link-to-zero-length cases as refusals. T13 and T14 pin the zero-length regular file,
//! and T20 to T22 pin the link cases that pass and the relative-path refusal.
//!
//! The aside is built from the canonical path's components by the guard-only builder
//! `pre_encryption_aside` (B1 to B15). Empty and `.` components are dropped, a `..`
//! is kept as written so the kernel resolves it at the probe (T17), and a path
//! that names no file has no aside, so no probe is made (T18, T19).
//!
//! Each test works in its own scratch directory under the system temp dir and
//! removes it on drop, so a failing assertion leaves nothing behind. No test
//! touches a real estate path.
//!
//! The vectors are split by behaviour into the modules below; the names, bytes and refusal
//! check they share are in `support`.

mod support;

mod aside_and_canonical_presence;
mod aside_builder;
mod entry_kinds_and_stat_errors;
mod path_spellings;
mod refusal_message;
mod relative_canonical;
// T20 and T21 plant symbolic links: unix only.
#[cfg(unix)]
mod symlinked_canonical;
mod zero_length_canonical;
