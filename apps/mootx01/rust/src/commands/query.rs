//! commands/query.rs — §4.6: one ARIA tool call from the command line.
//!
//! v1.0 transport: when the resident daemon is alive, POST the call over
//! loopback HTTP; otherwise spawn a short-lived `mootx01 serve` (stdio)
//! subprocess for the duration of the query. `--db` always uses the
//! subprocess path so the named estate is guaranteed (the resident daemon
//! serves its own estate).
//!
//! The verb is the ARIA tool name without the `moot_` prefix; remaining
//! `--key value` pairs become the tool arguments (values parsed as JSON when
//! they look like it, strings otherwise).
//!
//! Index: `run` is the command; its helpers live beside it in `query/`.

mod parse_kv_args;
mod run;
mod subprocess_call;
mod tools_call_frame;

pub use run::run;

#[cfg(test)]
mod tests;
