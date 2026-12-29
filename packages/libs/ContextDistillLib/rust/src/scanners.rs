//! Hand-written scanners for every compiled-regex constant in
//! distill_plus_converter.py.
//!
//! # Pattern inventory (all 26 compiled constants, definition order)
//!
//! Each scanner function mirrors one Python `re.compile(...)` constant.
//! The original Python pattern string is cited in each function's doc
//! comment so conformance reviewers can cross-check without opening the
//! oracle file.
//!
//! | Constant                | Python pattern (abbreviated)           |
//! |-------------------------|----------------------------------------|
//! | TRAILER_RE              | `(?P<trailer>\s+\(\*\[\s.*?\s\]\*\))\s*$` (DOTALL) |
//! | PIPE_SPLIT_RE           | `\s+\|\s+`                             |
//! | INLINE_NUMBERED_RE      | `(?:^|\s)(?P<marker>\d+[.)]\s+)`       |
//! | LIST_MARKER_RE          | `^\s*(?:[-*+•]|\d+[.)])\s+`            |
//! | WORD_RE                 | `[A-Za-z0-9]+(?:['-][A-Za-z0-9]+)*`   |
//! | NUMBER_RE               | `\b\d+(?:[.,]\d+)?\b`                  |
//! | DATE_RE                 | `\b(?:\d{4}-\d{2}-\d{2}...|\d{4})\b`  |
//! | CAPITALIZED_RE          | `\b[A-Z][A-Za-z0-9_-]+\b`             |
//! | GREETING_PREFIX_RE      | `^\s*(?:hi|hello|...)...` (IGNORECASE) |
//! | GREETING_ONLY_RE        | `^\s*(?:hi|hello|...)...$` (IGNORECASE)|
//! | DIALOGUE_FILLER_ONLY_RE | `^\s*(?:exactly|precisely|...)...$` (IGNORECASE) |
//! | REVISION_MARKER_RE      | `\b(?:revised|updated|final)\s+...\b` (IGNORECASE) |
//! | INITIAL_DRAFT_MARKER_RE | `\b(?:first|initial|original)\s+...\b` (IGNORECASE) |
//! | OPERATIVE_RE            | `^\s*(?:please\s+)?(?:amend|...)\b` (IGNORECASE) |
//! | TURN_FILLER_RE          | `^\s*(?:acknowledged|noted|...)...$` (IGNORECASE) |
//! | ASSISTANT_BOILERPLATE_RE| `^\s*(?:certainly|sure|...)...$` (IGNORECASE DOTALL) |
//! | EMBEDDED_USER_FACT_RE   | `(?:^|\n).*?(?P<fact>\d{4}-...\s[—-]\s*user:\s*[^\n]+)` (IGNORECASE) |
//! | FENCE_OPEN_RE           | `` ^\s*(`{3,}|~{3,}) ``               |
//! | MARKDOWN_HEADING_RE     | `^(?P<marks>#{1,6})\s+\S`              |
//! | BOLD_HEADING_RE         | `^\s*\*\*[^*\n]{1,120}\*\*\s*:?[ \t]*$` |
//! | FIELD_LINE_RE           | `^\s*[A-Za-z][A-Za-z0-9 _./()-]{0,80}:\s*\S` |
//! | TABLE_SEPARATOR_RE      | `^\s*\|?\s*:?-{3,}:?\s*(...)+\|?\s*$` |
//! | DIAGRAM_RE              | `[─-╿]|(?:--?>|==>|<--?)`   |
//! | POLARITY_ONLY_RE        | `^\s*(?:yes|no)\b[.!?\s]*$` (IGNORECASE) |
//! | TRANSFORM_FOLLOWUP_RE   | `\b(?:adapt|convert|...)...\b` (IGNORECASE) |
//! | QUANTITY_VALUE_RE       | `^[€£$]?\d+(?:[.,]\d+)?....$`         |
//!
//! # No regex engines
//! No `regex` crate or other pattern-matching engine: every scanner is a
//! hand-written state machine.
//!
//! # Unicode semantics
//! - `\s` → `python_text::is_python_whitespace()`: the 29-code-point Python
//!   `str.isspace()` set, not `char::is_whitespace()` (see `python_text`).
//! - `\b` (no `re.ASCII`) → `python_text::word_boundary_at` using
//!   Python's frozen `\w` class (L*, Nd, Nl, No and `_`).
//! - `\d` → `python_text::py_digit()`: Python's frozen Unicode decimal (Nd)
//!   class. Explicit `[0-9]` ranges in word, field and unit bodies stay ASCII.
//! - `IGNORECASE` → `py_ignorecase_eq`, CPython's per-scalar lowercase plus
//!   the extra equivalence classes in `re._casefix`; never full-fold expansion.
//!
//! # Code-point offsets
//! All `start_cp` / `end_cp` values are indices into the `Vec<char>`
//! representation of the input, matching Python's `match.start()` /
//! `match.end()` which count Unicode code points, not bytes.

mod scanner_match;
mod scanner_match_impl;
mod to_chars;
mod case_insensitive_match;
mod date_digits;
mod scan_trailer_re;
mod scan_pipe_split_re;
mod scan_inline_numbered_re;
mod scan_list_marker_re;
mod scan_word_re;
mod scan_number_re;
mod scan_date_re;
mod scan_capitalized_re;
mod scan_greeting_prefix_re;
mod scan_greeting_only_re;
mod scan_dialogue_filler_only_re;
mod scan_revision_marker_re;
mod scan_initial_draft_marker_re;
mod scan_operative_re;
mod scan_turn_filler_re;
mod scan_assistant_boilerplate_re;
mod scan_embedded_user_fact_re;
mod scan_fence_open_re;
mod scan_markdown_heading_re;
mod scan_bold_heading_re;
mod scan_field_line_re;
mod scan_table_separator_re;
mod scan_diagram_re;
mod scan_polarity_only_re;
mod scan_transform_followup_re;
mod scan_quantity_value_re;
mod scan_by_name;

pub use scanner_match::ScannerMatch;
pub use scan_trailer_re::scan_trailer_re;
pub use scan_pipe_split_re::scan_pipe_split_re;
pub use scan_inline_numbered_re::scan_inline_numbered_re;
pub use scan_list_marker_re::scan_list_marker_re;
pub use scan_word_re::scan_word_re;
pub use scan_number_re::scan_number_re;
pub use scan_date_re::scan_date_re;
pub use scan_capitalized_re::scan_capitalized_re;
pub use scan_greeting_prefix_re::scan_greeting_prefix_re;
pub use scan_greeting_only_re::scan_greeting_only_re;
pub use scan_dialogue_filler_only_re::scan_dialogue_filler_only_re;
pub use scan_revision_marker_re::scan_revision_marker_re;
pub use scan_initial_draft_marker_re::scan_initial_draft_marker_re;
pub use scan_operative_re::scan_operative_re;
pub use scan_turn_filler_re::scan_turn_filler_re;
pub use scan_assistant_boilerplate_re::scan_assistant_boilerplate_re;
pub use scan_embedded_user_fact_re::scan_embedded_user_fact_re;
pub use scan_fence_open_re::scan_fence_open_re;
pub use scan_markdown_heading_re::scan_markdown_heading_re;
pub use scan_bold_heading_re::scan_bold_heading_re;
pub use scan_field_line_re::scan_field_line_re;
pub use scan_table_separator_re::scan_table_separator_re;
pub use scan_diagram_re::scan_diagram_re;
pub use scan_polarity_only_re::scan_polarity_only_re;
pub use scan_transform_followup_re::scan_transform_followup_re;
pub use scan_quantity_value_re::scan_quantity_value_re;
pub use scan_by_name::scan_by_name;
