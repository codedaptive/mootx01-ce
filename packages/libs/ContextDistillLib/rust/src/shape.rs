//! Record-shape classification (port of record_shape_classifier.py).
//!
//! Deterministic, content-only structural classification with no ML
//! runtime. All decisions use integer counts and percentages, so results
//! are bit-identical to the Python oracle on the conformance vector set.
//!
//! ## No regex engines
//! The regex constants from the Python source are replaced by hand-written
//! scanners:
//!   - `\s`  → `is_python_whitespace()` (Python `isspace()` set, incl. U+001C-U+001F)
//!   - `\b`  → `py_word_char()` (Python's frozen `\w` class: L*, Nd, Nl, No, `_`)
//!   - `\d`  → `py_digit()` (Unicode decimal digits)
//!   - IGNORECASE → `py_ignorecase_eq()` (per-scalar regex equivalence)
//!
//! Indices are Unicode code points (`str::chars()`).
//!
//! Python `//` floors and Rust `/` truncates; every divisor here is
//! non-negative, so the two agree.

mod known_speakers;
mod shape_decision;
mod date_digits;
mod scan_tag_line;
mod scan_tag_line_with_body;
mod scan_date_lead;
mod scan_bullet_lead;
mod scan_heading_lead;
mod split_pipe_parts;
mod count_date_any;
mod count_number_any;
mod count_email;
mod pct;
mod classify_record;
mod nuextract_method_order;
mod qwen3_method_order;

pub use shape_decision::ShapeDecision;
pub use classify_record::classify_record;
pub use nuextract_method_order::nuextract_method_order;
pub use qwen3_method_order::qwen3_method_order;
pub(crate) use known_speakers::KNOWN_SPEAKERS;
pub(crate) use scan_tag_line_with_body::scan_tag_line_with_body;
pub(crate) use scan_date_lead::scan_date_lead;
pub(crate) use scan_bullet_lead::scan_bullet_lead;
pub(crate) use scan_heading_lead::scan_heading_lead;
