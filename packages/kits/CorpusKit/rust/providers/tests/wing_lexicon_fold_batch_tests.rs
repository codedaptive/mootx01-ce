//! `fold_mutations` folds one source transaction's
//! changes to a wing with one counts decode and one save. The shared vector
//! `packages/kits/CorpusKit/Tests/Conformance/wing_lexicon_fold_v1.json` holds
//! the bytes the one-at-a-time fold wrote for the same sequences.

mod fold_mutations;
mod shared_vector;
mod support;
mod timestamps;
