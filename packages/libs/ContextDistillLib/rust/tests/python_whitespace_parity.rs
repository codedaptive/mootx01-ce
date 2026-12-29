//! Python whitespace parity (Rust port).
//!
//! Python's `str.isspace()` (which `\s` and `str.strip()` follow) accepts
//! U+001C..U+001F. Rust's `char::is_whitespace()` does not, so every Rust
//! consumer that trims or splits on whitespace must use `is_python_whitespace`
//! or `py_strip`, never `char::is_whitespace()`. The vectors here cover the
//! predicate itself, `py_strip`, the shape classifier's tag-line parser
//! and the atoms speaker-turn parser.
//!
//! Expected values were computed with `python3 -I` (CPython 3.14.6) against
//! Tests/ContextDistillLibTests/Oracle/record_shape_classifier.py and
//! distill_plus_converter.py. The 29-code-point `str.isspace()` set was also
//! verified identical under CPython 3.15.0 / Unicode 17.0.0, the runtime that
//! generated the frozen class tables in `python_regex_classes.rs` and
//! `PythonRegexClasses.swift`.
//! Tests named `*_control*` pin oracle behaviour. The other tests cover
//! U+001C..U+001F and pin the oracle result, so a return to
//! `char::is_whitespace()` semantics fails them.

mod support;

mod atoms_turns;
mod predicate;
mod shape_tag_lines;
