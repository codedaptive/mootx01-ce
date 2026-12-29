//! commands/status.rs — §4.5: server state, active estate (its file, its
//! fact confidence floor, its installed models and the fact chain's stage
//! switches), wired clients.
//!
//! Liveness is determined by the daemon's port file plus a loopback TCP probe —
//! the resident daemon writes `daemon.port` in the configuration directory and
//! `estate.pid` in the estate it serves (serve, §3); a TCP probe of the
//! recorded port is portable across Unix and Windows where a kill(pid, 0)
//! check is not. Stale pid/port files are cleaned here.
//!
//! Wired-client detection is format-aware (JSON / TOML / YAML), matching the
//! format of each client's config (`McpClient::wired`).

mod format_bytes;
mod run;

pub use run::run;

#[cfg(test)]
mod tests;
