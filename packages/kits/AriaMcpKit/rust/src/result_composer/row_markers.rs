//! The fixed row-text tokens: the S1/S2/S4/S5 field separator and the three
//! subject-slot markers. One family of constants, kept in one file because
//! every renderer and both ports key off these exact strings.

/// The three-character S1/S2/S4/S5 field separator (space, U+00B7, space).
/// Guaranteed never to appear inside a value after normalization.
pub const SEP: &str = " \u{00B7} ";

/// Subject-slot marker for a restricted drawer (sensitivity: restricted).
/// Canonical sensitivity-marker vocabulary, identical in both ports; grant
/// workflows key off this exact string.
pub const RESTRICTED_MARKER: &str = "[sensitivity: restricted — content redacted]";

/// Subject-slot marker for a secret drawer (sensitivity: secret).
/// Canonical sensitivity-marker vocabulary, identical in both ports.
pub const SECRET_MARKER: &str =
    "[sensitivity: secret — content access requires explicit grant]";

/// Subject-slot marker when the drawer has no stored subject (subject-debt signal).
pub const NO_SUBJECT_MARKER: &str = "(no subject)";
