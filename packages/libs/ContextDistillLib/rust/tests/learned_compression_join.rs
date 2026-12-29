//! Learned-evidence compression join vectors.
//!
//! The vectors in Tests/ContextDistillLibTests/Vectors/learned-compression-join.json
//! state the join rule for kept words. Adjacent kept words keep the source text
//! between them. Non-adjacent kept words are separated by " … ", or by "\n…\n" when
//! the source gap between them contains a newline. Text before the first and after
//! the last kept word is dropped.
//!
//! Each case is one attributed block scored by a TokenScorer that returns the case's
//! spans and keep scores as given. Every case runs before the test reports, so one run
//! lists every case that disagrees with the vector file.
//!
//! The vector file is parsed with serde_json. No regex is used.

mod support;

mod check_case;
mod parse_suite;

mod join;
mod vector_file;
