// manager_cli.rs — CLI argument parsing and one-shot command dispatch.
//
// The CLI surface: argument parsing into a typed command, and the driver that
// runs a one-shot command against a MootManager. Kept in the library (not just
// the binary) so tests exercise the full parse→dispatch path without spawning a
// process.
//
// Command surface:
//   moot-mgr monitoring on        — set the global switch ON (broadcast)
//   moot-mgr monitoring off       — set the global switch OFF (broadcast)
//   moot-mgr monitoring status    — print "ON"/"OFF"
//   moot-mgr retention run        — run one retention pass now
//   moot-mgr status               — print the full read/status surface
//   moot-mgr serve                — run the resident host (long-running)
//   moot-mgr help                 — usage
//
// Each item lives in its own file under `manager_cli/`, re-exported here,
// so every item is reachable as `crate::manager_cli::X`.

mod manager_command;
mod parse;
mod run;
mod usage;

pub use manager_command::ManagerCommand;
pub use parse::parse;
pub use run::run;
pub use usage::usage;
