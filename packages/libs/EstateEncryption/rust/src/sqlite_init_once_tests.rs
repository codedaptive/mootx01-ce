//! The first `sqlite3_initialize()` result is recorded once, and a failed result
//! refuses every connection open routed through `sqlite_open_v2`. These R-14 twins
//! drive the cached-result seam through the open itself, `open_raw`, the live
//! linked-engine check and the manifest check. The refusal must propagate unchanged
//! without creating a database file. The live test uses no override.
//!
//! The `dqs_` twins in `dqs_sql_guards` and `dqs_configuration` pin S-74: after every
//! successful open through `sqlite_open_v2`, double-quoted string literals are off for DML and for DDL. Ordinary
//! single-quoted SQL and quoted identifiers must still work, and an ordinary open failure
//! stays an inner `Err`. Refusal and SQL guards drive the public entry point without a
//! seam; configuration-failure twins inject only the failing per-connection config call.

mod support;

mod dqs_configuration;
mod dqs_sql_guards;
mod init_refusal;
