//! Binary gates for multi-estate mounting (contract `multi-estate-mount`, rows
//! C1 to C5): `db mount` and `db unmount` on the install catalog, the `(active)`
//! and `(mounted)` markers `db list` prints, the `serve --mount` refusals, and the
//! `Recorded mounts:` section of `status`. The frozen `serve --in-memory` refusal
//! (CLI SPEC § 5.4) is gated here too.
//!
//! Every test drives the real binary against a scratch HOME and XDG_DATA_HOME, so
//! nothing reads or writes the developer's catalog. Catalog states a test needs
//! beyond what `db create` makes are written into `estatecatalog.json` directly.
//! The `mounted` key is the list GeniusLocusKit's `CatalogFile` reads and writes.
//! That keeps each test independent of the command it does not exercise.
//!
//! `serve` runs until it is stopped. Its refusals exit at once and are checked
//! with a hard limit on the child: a serve that does not refuse is killed and the
//! test fails. A serve that starts is watched until a line or a file appears,
//! then killed. That covers the notice before a non-active `--db`, a mount that
//! opens, and a mount that is skipped and reported while the serve carries on
//! (R-301). Because the child is killed, the exit status of a normal stop is not
//! observed here; `serve.rs` returns `exit::OK` once the runtime returns.
//!
//! The live-resident check on a mount (a live resident already serving it) is
//! not tested here: it needs a live process.
//!
//! The tests live in `tests/integration/multi_estate_mount/`, one file per behaviour; shared setup is in
//! `messages`, `scratch_tree`, `commands`, `serve_runs`, `fixtures`, `assertions` and `scratch`
//! (`tests/support/scratch.rs`).

#![cfg(unix)]

mod assertions;
mod c1_mount;
mod c2_unmount;
mod c3_db_list;
mod c4_serve_mount_opens;
mod c4_serve_notices_and_http_port;
mod c4_serve_refusals;
mod c4_serve_skipped_mounts;
mod c5_status;
mod commands;
mod fixtures;
mod messages;
#[path = "../../support/scratch.rs"]
mod scratch;
mod scratch_tree;
mod serve_posture_and_in_memory;
mod serve_runs;
