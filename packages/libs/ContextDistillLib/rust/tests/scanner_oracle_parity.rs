//! Scanner parity with the Python oracle, including inline markers, turn fillers,
//! table separators and Unicode word-boundary controls.
//!
//! The oracle's scanner vectors (scanner-vectors-v22.json) run every regex with
//! `finditer`, so each expectation here is the `finditer` result. Spans are
//! code-point offsets. `groups[0]` is the full match, and `groups[1..]` are the
//! capturing groups in order.
//!
//! Expected values were computed with `python3 -I` (CPython 3.14.6) against
//! Tests/ContextDistillLibTests/Oracle/distill_plus_converter.py and re-checked
//! under CPython 3.15.0 / Unicode 17.0.0, which generated the frozen class tables.
//! The tests pin scanner output to the oracle, including control cases.

mod support;

mod inline_numbered;
mod table_separator;
mod turn_filler;
mod unicode_boundary;
