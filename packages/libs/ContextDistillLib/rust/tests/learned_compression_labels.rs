//! Learned-evidence compression label and score-tie vectors.
//!
//! The vectors in Tests/ContextDistillLibTests/Vectors/learned-compression-labels.json
//! state two rules for the generic-scorer path.
//!
//! Speaker-label rule (`speakerLabel` cases): a kept word inside a speaker turn also keeps
//! that turn's speaker-label words, and the label words count against the budget together
//! with the word. A candidate whose total cost exceeds the target is rolled back with its
//! labels.
//!
//! Score-tie rule (`scoreTie` cases): candidates whose keep scores compare equal, including
//! -0.0 and 0.0, are taken in source order.
//!
//! Each case is one attributed block scored by a TokenScorer that returns the case's spans
//! and keep scores as given. Every case of a rule runs before that rule's test reports, so
//! one run lists every case that disagrees with the vector file.
//!
//! The vector file is parsed with serde_json. No regex is used.

mod support;

mod assert_rule_matches;
mod check_case;
mod parse_suite;

mod rules;
mod vector_file;
