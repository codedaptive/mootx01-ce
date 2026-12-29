//! The fact-derivation acceptance source.
//!
//! Filters and status counts use an installed `FactDerivationAcceptanceSource`
//! for the format branch and acceptance pointer instead of reading GLK-owned
//! data. Without a source, those operations read it directly when needed; the
//! static probe without a source also reads the format directly.
//!
//! - The format branch and the pointer read agree with direct reads on the same data.
//! - The tested fact read paths succeed with a source on an estate with neither
//!   GLK table; a control read without the source fails.
//! - A failing source is returned as an error, never read as absent.
//! - Installing reports whether a source is now installed, and `None` clears
//!   it, restoring the table read.
//! - A filter or status count reads the installed source once: a source
//!   installed during the operation is not asked until the next one.
//!
//! Twin of the Swift `FactDerivationAcceptanceSourceTests` (R-14).

mod bound_fact_support;
mod support;
mod format_branch;
mod pointer_seam;
mod failing_seam;
mod replaced_source;
mod install;
