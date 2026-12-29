//! The directory guard around the encrypting copy and its siblings (contract vectors
//! T1 to T11 and W1 to W3, shared with the Swift port, and one Extra symbolic-link
//! vector that the Swift port also carries).
//!
//! `migrate` works in `<estate>.encrypting`. A REGULAR file there is a stale copy from
//! an interrupted run, untrusted by definition, and is removed (T7). A
//! DIRECTORY at `<estate>.encrypting` or at `<estate>.encrypting-journal` is not a
//! leftover copy and is never deleted: `migrate` refuses it with
//! `MigrationError::EncryptingPathIsDirectory` before the stale copy is removed and
//! before the daemon is queried or stopped (T1 to T3). The check is an lstat, so a
//! symbolic link is not a directory for this guard even when it points at one; it is
//! unlinked.
//!
//! `remove_database` removes the path and its `-wal`, `-shm` and `-journal` siblings,
//! but only an entry that is not a directory. A directory at any of those names stays
//! with its contents, and a symbolic link is unlinked, never followed (T5, T6).
//!
//! T8 covers the names the early guard does not check: a directory at `-wal` or
//! `-shm` is not removed by `migrate`, and the export refuses the destination family
//! instead.
//!
//! R-213 (vectors T9 to T11 and W1 to W3, twinned with the Swift port under the same
//! names) extends the guard to the three swap names. `migrate` checks
//! `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` and `<estate>.pre-encryption-shm`
//! with lstat after the two `.encrypting` names, so the first directory among the five
//! names is the one refused (T9, T10). A symbolic link at a swap name is not refused (T11).
//! The swap itself never deletes a directory. Its step 1 handles each sidelined name
//! (`<estate>.pre-encryption-wal`, then `-shm`) first, whether or not the estate has that
//! sibling (R-243): it refuses a directory there before anything is removed or moved, and
//! unlinks a regular file or a symbolic link there, never following it. Only then does it
//! probe the estate's sibling and move it. The link and the copy rename never replace a
//! directory either, so a directory at a swap name fails the reporting swap, which unwinds
//! and keeps the directory, the estate's bytes and the siblings (W1). W1 includes an empty
//! directory at a sidelined name with a directory beside it, the one shape where a move would
//! replace an inode. A regular file at a swap name is removed and the swap lands (W2). A
//! symbolic link at a swap name is unlinked, never followed (W3, and T11 through `migrate`).
//! W1 to W3 call `swap_in_encrypted_copy_reporting` directly, with no SQLite.
//!
//! R-243 (three more vectors, twinned with the Swift port under the same names) pins the
//! cases where the estate has no sibling for the sidelined name. A directory there fails the
//! reporting swap with `could not clear <sidelined>: it is a directory` (the W1 cause for the
//! sidelined names, whether or not the sibling exists), and a stale regular file there is
//! removed by a swap that lands. A directory at the estate's own `-wal` is a sibling: it is
//! moved, never removed, and the outcome reports it as kept.
//!
//! T4 is split: the refusal's Display text for a fixed path touches no file and is the
//! unit test `t04_refusal_message_is_pinned_verbatim` in src/encrypting_dir_guard_tests.rs;
//! the error `migrate` returns for a directory at the copy path is
//! `t04_migrate_returns_the_pinned_refusal` here.
//!
//! Every test here plants real files, directories or links, most of them beside a real
//! SQLite estate, so they are in the integration group. Each works in its own scratch
//! directory under the system temp dir and removes it on drop. No test touches a real
//! estate path.
//!
//! The vectors are split by behaviour into the modules below; the fixtures, seams and
//! checks they share are in `support`.

mod support;

mod encrypting_names;
mod guard_passes;
mod no_sibling_preclean;
mod remove_database;
mod reporting_swap;
mod swap_names_migrate;
