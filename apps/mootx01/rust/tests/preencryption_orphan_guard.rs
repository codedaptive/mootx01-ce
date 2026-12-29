//! Binary gates for the pre-encryption orphan guard (feature preencryption-orphan-guard,
//! mootx01 wiring). An estate directory that holds `estate.sqlite.pre-encryption` and
//! no file at `estate.sqlite` is what an interrupted encryption leaves behind: the
//! plaintext copy is the only copy of the data. An entry point that creates an estate
//! at the canonical path would start a new, empty estate beside that copy. Each such
//! entry point must refuse, name the aside path as the recovery, and change nothing.
//!
//! Entry points covered, each driven through the real `mootx01` binary:
//!   - `db create <name>` (encrypted default) and `db create <name> --no-encrypt`;
//!   - `install` (encrypted default) and `install --no-encrypt`;
//!   - `upgrade --backfill-only --db <dir>/<name>` on a transient estate directory, and
//!     `upgrade --check` on the default estate;
//!   - `serve` with no transport flag, which is stdio;
//!   - `serve --in-memory --http <port> --mount lab --mount work` with `lab` registered and
//!     its file moved aside. The orphan check skips and reports `lab` (R-301) and the serve
//!     carries on with `work`; `lab` is left byte-for-byte as it was;
//!   - `preference list` on the default estate, with HOME set and with HOME removed;
//!   - `facts floor` on the default estate. `facts`, `jev-judge` and `recall-effort`
//!     resolve their estate through the same `preference::estate_path`, so one `facts`
//!     run stands for the three.
//!
//! The guard itself is `persistence_kit::check_pre_encryption_orphan`. These tests
//! do not name it. They check the refusal contract that MOOTX01_CLI_SPEC § 5.20 and
//! MOOTX01_CLI_INTERFACE § 2.5 pin: exit code 1, the per-command stderr prefix, the
//! refusal sentence with the aside path, and an estate directory and key backup folder
//! that are byte-for-byte as they were. A change to the sentence or a prefix is a change
//! to those documents first; the tests follow them.
//!
//! Each run gets a fresh scratch tree used as HOME and XDG_DATA_HOME, the same harness
//! as `install_no_encrypt_posture/support.rs`. A run that does not refuse is stopped at
//! `RUN_DEADLINE` and reported as not refusing. A refusal exits at once, so the
//! deadline only bounds a run that is wrong.
//!
//! The pieces live in `preencryption_orphan_guard/`: shared setup in `scratch`,
//! `scratch_run_until_file`, `refusal` and `tree`, the tests in the other three.

#![cfg(unix)]

mod create_install_upgrade_refusals;
mod mount_skip;
mod refusal;
mod scratch;
mod scratch_run_until_file;
mod serve_and_estate_path_refusals;
mod tree;
