// counts_upgrade.rs: the module index of the frozen retired-counts upgrade: its entry, validator and report types.
//! Frozen upgrade-only classification of retired maintained-count frames.
//!
//! This private validator recognizes the codec-one writers of the stable v1.0.40
//! release at 06574f2c377ef384cf814bb99286abd70dc860cd (tag v1.0.40): RI writes
//! identity, seed, then sorted term/2048-float vectors; LSA writes identity, seed,
//! document count, then sorted term/dense-vocabulary-index pairs (not document
//! frequencies). The stable source is the validation authority; the supplementary
//! generator-transcription proof commit (its id is the provenance.proof block of
//! retired_counts_upgrade_vectors.json) is not the stable receipt.
//! It is deliberately independent of runtime provider decoders and codec versions.

mod retired_models;
use retired_models::{LSA, RI};
mod failure;
use failure::failure;
mod run;
pub(crate) use run::run;
mod scan;
use scan::scan;
mod classify;
use classify::classify;
mod validate;
use validate::validate;

mod corpus_counts_upgrade_report;
pub use corpus_counts_upgrade_report::CorpusCountsUpgradeReport;
mod corpus_counts_upgrade_observation;
pub use corpus_counts_upgrade_observation::CorpusCountsUpgradeObservation;
mod corpus_counts_upgrade_classification;
pub use corpus_counts_upgrade_classification::CorpusCountsUpgradeClassification;
mod corpus_counts_upgrade_reason;
pub use corpus_counts_upgrade_reason::CorpusCountsUpgradeReason;
mod corpus_counts_upgrade_action;
pub use corpus_counts_upgrade_action::CorpusCountsUpgradeAction;
