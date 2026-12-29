//! core/resident_marker.rs — the resident writer's marker, `estate.pid` in
//! the estate directory it serves.
//!
//! A stdio `serve` reads it to decide whether to forward to a live resident
//! instead of opening the estate as a second writer; `status` reports
//! it; the upgrade quiesce reads it to know whether a resident must be
//! stopped around a migration.
//!
//! The marker names the process THREE ways, one per line:
//!
//!   1. its pid;
//!   2. its start token — the instant the kernel started that process
//!      (`process_start_token`), which with the pid identifies one process
//!      for the life of the machine. A pid alone does not: the operating
//!      system reuses the number, and a marker left by a resident that
//!      exited then names whatever process holds the number next, possibly
//!      another mootx01 process; the token tells the two apart.
//!   3. the loopback port the resident bound, so a forward goes to THIS
//!      estate's resident and never to whichever daemon holds the install's
//!      port.
//!
//! A marker with only the pid line still parses. It never names a live resident:
//! `names_live_resident` requires the start token.

mod methods;
mod process_start_token;

pub use process_start_token::process_start_token;

/// One resident's marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResidentMarker {
    /// The resident's pid.
    pub pid: u32,
    /// The resident's start token; None when the marker has no token line, or on
    /// a platform without a start-time source.
    pub start_token: Option<u64>,
    /// The loopback port the resident bound; None when the marker has no port line.
    pub port: Option<u16>,
}
