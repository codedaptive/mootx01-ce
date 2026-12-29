//! Locus-owned P06 cohort admission and public Q05 term/recall paths.

mod build_wing_lexicon_in;
mod eligibility;
mod estate_coordinator_commit_wing_lexicon;
mod estate_coordinator_prepare_wing_lexicon_work;
mod expand;
mod fold_mutation;
mod install_observer;
mod owed_wings;
mod query;
mod read_sources_placement;
mod rebuild;
mod recall;
mod run_wing_lexicon;
mod sources_placement;
mod wing_lexicon_documents_in;
mod wing_lexicon_eligible_in;
mod wing_lexicon_max_documents;
mod wing_lexicon_mutation_observer;
mod wing_lexicon_mutation_session;
mod wing_lexicon_ran;
mod wing_lexicon_step;
mod wing_lexicon_verdict;
mod wing_lexicon_work;

use build_wing_lexicon_in::build_wing_lexicon_in;
pub(crate) use run_wing_lexicon::run_wing_lexicon;
pub(crate) use sources_placement::SourcesPlacement;
use wing_lexicon_documents_in::wing_lexicon_documents_in;
use wing_lexicon_eligible_in::wing_lexicon_eligible_in;
pub(crate) use wing_lexicon_ran::WingLexiconRan;
use wing_lexicon_step::WingLexiconStep;
use wing_lexicon_verdict::WingLexiconVerdict;
pub(crate) use wing_lexicon_work::WingLexiconWork;
pub(crate) use wing_lexicon_max_documents::WING_LEXICON_MAX_DOCUMENTS;
pub(crate) use wing_lexicon_mutation_observer::WingLexiconMutationObserver;
pub(crate) use wing_lexicon_mutation_session::WingLexiconMutationSession;

#[cfg(test)]
mod capture_batch_wing_lexicon_tests;
