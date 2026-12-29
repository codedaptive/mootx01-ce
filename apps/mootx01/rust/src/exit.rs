//! `exit`: the exit-code table. One table of constants, kept whole.

/// Success (including "Already up to date").
pub const OK: u8 = 0;
/// Operational failure: bad estate name, daemon unreachable, checksum
/// mismatch, malformed config.
pub const FAILURE: u8 = 1;
/// Usage error: unknown subcommand, bad flag, missing argument.
pub const USAGE: u8 = 64;
/// EX_TEMPFAIL in sysexits.h: the gate liveness exit of a resident serve
/// whose request gate stopped making progress (CLI SPEC § 5.2). No other
/// exit uses it, so the code alone names this exit.
pub const GATE_LIVENESS: u8 = 75;
