//! LocusKit error type.
//!
//! Every failure mode LocusKit surfaces is enumerated here so callers can
//! recover specifically — for example, treating a missing drawer as a
//! routine query miss while still propagating SQLite failures.

mod locus_kit_error;
mod locus_kit_error_eq;
mod locus_kit_error_std_error;
mod locus_kit_error_upgrade;

pub use self::locus_kit_error::LocusKitError;

#[path = "error_display.rs"]
mod display;

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
