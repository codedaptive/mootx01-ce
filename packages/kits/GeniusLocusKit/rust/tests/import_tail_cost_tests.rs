//! The derived-signal tail of an import costs what the touched wings hold,
//! not what the estate holds, and never fails after the rows are written:
//! - the wing LSA cohort is one indexed wing read, not a walk of every
//!   active drawer in the estate (rows read do not grow with other wings);
//! - the topic pass visits only the rooms of the touched wings (queries do
//!   not grow with the rooms of other wings);
//! - a wing over the test's lowered lexicon budget is skipped and reported
//!   owed, as the duty reports it, and the call still succeeds;
//! - a capture batch folds the wing lexicon once, with the same counts as
//!   one capture at a time.
//! Twin of Swift `ImportTailCostTests`.

mod batch_fold;
mod cohort_reads;
mod inline_limit;
mod lexicon_currency;
mod owed_lexicons;
mod support;
