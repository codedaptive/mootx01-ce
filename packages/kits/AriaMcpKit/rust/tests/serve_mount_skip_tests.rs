//! A serve opens its mounts one by one. A mount that fails is reported on
//! stderr with one typed line and skipped; the other mounts open and are hosted, and
//! the serve runs as a normal serve. A default estate that fails to open still ends
//! the process with status 1, and the whole-serve refusals (mounts on the stdio
//! transport) stay fatal.
//!
//! The skip line is
//! `mootx01 serve: mount '{name}' skipped: {message}; {action}.`. A mount recorded
//! in the estate catalog is named by its recorded name and its action is
//! ``run `mootx01 db unmount {name}` ``; a mount given on the command line is
//! named `#{position} {masked}`, its 1-based position among the command line's
//! `--mount` arguments and its argument with the password masked by
//! `redact_connection_password`, and its action is
//! ``remove `--mount {name}` from the command``. A mount both recorded and given by
//! `--mount` is named by its recorded name and its action is
//! ``run `mootx01 db unmount {name}` and remove `--mount #{position} {masked}` from the command``.
//! The message is
//! the mount's open error verbatim, the directory-repeat text, or the estate-file
//! repeat text (a hard link or a symlinked `estate.sqlite` onto a served estate's
//! file). The reporter installed with `install_mount_skip_reporter` receives a typed
//! report whose line is exactly as stderr carries it, and nothing for a fatal refusal.
//!
//! `run_mounted` serves until the transport stops and exits on a whole-serve refusal,
//! so each gate drives the real entry point in a child process: the parent
//! re-executes this test binary with a case variable set, running only
//! `serve_mount_skip_child`. The child points HOME, the XDG directories, TMPDIR and
//! the estate configuration directory at a scratch root, builds the case's fixtures
//! there, prints each fixture's estate UUID on stderr, and calls `run_mounted` with
//! `MOOTX01_HTTP_PORT=0` (an ephemeral loopback port). The parent reads the child's
//! stderr line by line through a channel with a hard deadline, never sleeping. A
//! serving child prints the transport's listening line with its port; the parent then
//! reads `GET /api/admin/estates` on that port, checks that every served estate is
//! still open (`mountState` `mounted`, not `closed`) under a serving host, and kills
//! the child. A refused serve
//! closes stderr and exits; the parent then reads the exit status.
//! The spawn is crate-visible so `mount_skip_report_tests` can use it.
//! Serving cases need the live port and forced shutdown; fatal cases call process::exit. The child also sets the catalog fallback and
//! HOME/XDG state read by every registry constructor on unrelated threads.
//!
//! The tests live in `serve_mount_skip_tests/`: `child.rs` holds the child half,
//! `serve_child.rs` the parent's handle on it, `served_listing.rs` the admin
//! listing check, and `support.rs` the shared keys, fixture builders, directory
//! digests and expected skip-line text. This file is loaded by `#[path]` from
//! `integration/main.rs`, so each child module names its file by `#[path]`.
//! `mount_skip_report_tests.rs` and `mount_skip_report_support.rs` import the
//! re-exported child handle and fixture builders from this module.

#[path = "serve_mount_skip_tests/support.rs"]
mod support;
#[path = "serve_mount_skip_tests/serve_child.rs"]
mod serve_child;
#[path = "serve_mount_skip_tests/served_listing.rs"]
mod served_listing;
#[path = "serve_mount_skip_tests/child.rs"]
mod child;
#[path = "serve_mount_skip_tests/failing_and_repeated_directory.rs"]
mod failing_and_repeated_directory;
#[path = "serve_mount_skip_tests/repeated_default.rs"]
mod repeated_default;
#[path = "serve_mount_skip_tests/repeated_through_links.rs"]
mod repeated_through_links;
#[path = "serve_mount_skip_tests/failed_first_run.rs"]
mod failed_first_run;
#[path = "serve_mount_skip_tests/fatal_refusals.rs"]
mod fatal_refusals;

pub(crate) use serve_child::{Outcome, ServeChild};
pub(crate) use support::{current_estate, failing, plaintext, record_in, recorded};
