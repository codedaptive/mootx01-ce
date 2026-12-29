//! Recall time convergence. `recall_trace.recalledAt` has one text form:
//! `YYYY-MM-DDTHH:MM:SS.fffZ`, the millisecond form that
//! `persistence_kit::timestamp::format_iso8601` writes (LOCUSKIT_SPEC I-7).
//! Some stored rows use the whole-second form `YYYY-MM-DDTHH:MM:SSZ`. The
//! window reads compare the column as TEXT, and `...:00Z` sorts after every
//! `...:00.fffZ` of its second, so such a row behaves as if recalled at the end
//! of its second: a window ending at that second's start leaves it out, and a
//! prune cutoff inside that second keeps it.
//!
//! The pass reads the column as the stored text: the caller hands it a SQLite
//! storage that was NOT opened with the LocusKit schema, so the reader decodes
//! no column as a timestamp. (A schema-opened storage decodes the column, and
//! one stored text the reader refuses, PERSISTENCEKIT_SPEC I-3, would fail the
//! whole query and so the step on every rerun.) It selects candidates with
//! `LIKE '____-__-__T__:__:__Z'` (twenty characters; SQLite's LIKE ignores
//! ASCII case and `_` matches any character, so this is a superset of the
//! whole-second shape and never matches the twenty-four-character millisecond
//! form), parses each text with `parse_iso8601`, and writes each one that
//! parses back by primary key as `TypedValue::Timestamp`, which the SQLite
//! writer prints in the millisecond form. A text the reader refuses (a
//! lowercase `t`/`z`, hour 24, not a date) is left as it is and counted
//! `unreadable`; no writer produces one. Nothing else on the row changes. A
//! second pass rewrites nothing. A row-store `update` writes no audit record.
//!
//! SQLite only. PostgreSQL stores the column as a native TIMESTAMPTZ, which
//! has no text form, and its fixes are forward-only (no historical repair);
//! the in-memory backend holds no estate across an upgrade. On either the
//! pass reports nothing done.
//!
//! Not a format capsule: a peer on an earlier Rust build can still write a
//! whole-second row after this device converged, so `mootx01 upgrade` runs the
//! pass on every invocation.

mod converge_recall_trace_times;
mod recall_time_convergence_error;
mod recall_time_convergence_report;

pub use converge_recall_trace_times::converge_recall_trace_times;
pub use recall_time_convergence_error::RecallTimeConvergenceError;
pub use recall_time_convergence_report::RecallTimeConvergenceReport;
