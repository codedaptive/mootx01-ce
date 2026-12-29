//! G-16 parity with the Python oracle, one #[test] per vector section.
//!
//! Expectations are read from Tests/ContextDistillLibTests/Vectors/g16-oracle-parity.json,
//! which Tests/ContextDistillLibTests/Oracle/gen_g16_vectors.py writes from the frozen Python
//! oracle. No expected value in this file is written by hand.
//!
//! Each test walks every case in its section. A case that differs, or panics, is recorded by
//! name, and the test fails once at the end with the count and one line per differing case.
//! Offsets are zero-based Unicode code-point indices, half-open. Control characters in the JSON
//! arrive as the code points the oracle received (U+001C and so on).
//!
//! Binding notes:
//! - casefold_table and ignorecase_pairs use crate-private helpers, so their tests live in
//!   src/python_text/g16_tests.rs (`python_text::g16_tests`).
//! - Python str.splitlines() is implemented by the crate-private py_splitlines helper. Its
//!   effect is checked through shape's `features.lines` and `features.average_line_chars`.
//! - The shared crate-private normalized_atom_text helper is checked in src/atoms/tests.rs against
//!   the normalized_atom_text section, including all 42 cases.
//! - source_occurrences and revision_marker are bound here to public decisions. The full
//!   source occurrence positions and matched text are also checked in src/distiller/tests.rs.
//! - The private learned-compression tokenizer and coverage checks are exercised in
//!   src/learned_evidence_compression/tests.rs against the py_whitespace_tokens section.

mod support;

mod projection_checks;
mod regex_class_check;
mod speaker_checks;
mod text_checks;

mod projection;
mod regex_class;
mod speakers;
mod text;
