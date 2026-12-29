// word_class.rs — Word class label for FDC encoder Step 1
//
// The enum is string-backed (noun/verb/other) to match the shared serialization
// contract and conformance vectors.
//
// Also owns `NovelTokenTaggerChoice`: the estate-creation-time selection of
// which novel-token tagger to use. It mirrors the same-named type in
// PersistenceKit. `NlTagger` is a schema-parity variant only: PersistenceKit's
// `new_with_tagger` rejects it, and `word_class_with_tagger` treats it as HMM
// because no NaturalLanguage framework is available here. That path is reached
// only for configurations written elsewhere and read back here.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

mod default_for_novel_token_tagger_choice;
mod hmm_tag;
mod hmm_tag_with_choice;
mod novel_token_tagger_choice;

pub use hmm_tag::hmm_tag;
pub use hmm_tag_with_choice::hmm_tag_with_choice;
pub use novel_token_tagger_choice::NovelTokenTaggerChoice;

/// The word class of a single token under FDC encoder Step 1.
/// `.other` is the discard bucket: any token the encoder will not carry forward.
/// String-backed so it serializes to the shared JSON form.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WordClass {
    Noun,
    Verb,
    Other,
}

// ---------------------------------------------------------------------------
// Deterministic HMM/Viterbi novel-token tagger (the Rust port's only tagger)
//
// Model weights are loaded from the frozen checked-in artifact
//   ../../Sources/LatticeLib/Resources/HMMTaggerModel.json
// embedded at compile time via `include_bytes!`, the same pattern as
// `qid_closure.rs`. Training: MASC 3.0.0 Penn Treebank (CC BY 3.0 US) via the
// HMM-training ETL (EE build tooling).
//
// CONTRACT (load-bearing): output must be byte-identical across ports.
// Scoring is INTEGER (fixed-point log-weights, scale 1000): pure add + max,
// no floating point. This is NOT required to match Apple's NLTagger — Apple and
// this HMM are different engines. The guarantee is cross-platform
// self-consistency of the HMM path. The shared fixture
// tests/fixtures/tag_conformance.json gates byte-identity.
// ---------------------------------------------------------------------------

/// The morphological observation alphabet.
/// The integer discriminants are part of the contract (emission columns).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Obs {
    NonAlpha = 0,
    SuffixIng = 1,
    SuffixEd = 2,
    SuffixIzeIse = 3,
    SuffixAte = 4,
    SuffixTion = 5,
    SuffixNess = 6,
    SuffixMent = 7,
    SuffixItyTy = 8,
    SuffixErOrAr = 9,
    SuffixLy = 10,
    Plain = 11,
}

// ---------------------------------------------------------------------------
// Frozen model loading: include_bytes! at compile time, parsed once per process
// via OnceLock. The artifact path is relative to this source file, because
// include_bytes! resolves relative to the source file, not the crate root.
// ---------------------------------------------------------------------------

/// The on-disk schema of HMMTaggerModel.json. Snake_case matches the JSON
/// keys produced by the ETL script (sort_keys=True, Python snake_case).
#[derive(Deserialize)]
struct ModelArtifact {
    initial_weights: Vec<i32>,
    emission_weights: Vec<Vec<i32>>,
}

/// The embedded JSON bytes of HMMTaggerModel.json. Embedded at compile time;
/// the artifact is pinned in the repository alongside the Rust source.
static MODEL_BYTES: &[u8] =
    include_bytes!("../../Sources/LatticeLib/Resources/HMMTaggerModel.json");

/// The parsed model, initialized once per process. Falls back to the known
/// trained values if JSON parsing fails (build-time invariant — the artifact
/// is always present and correctly formed).
static MODEL: OnceLock<ModelArtifact> = OnceLock::new();

fn model() -> &'static ModelArtifact {
    MODEL.get_or_init(|| {
        serde_json::from_slice::<ModelArtifact>(MODEL_BYTES).unwrap_or_else(|_| {
            // Fallback: the trained values the artifact encodes (MASC 3.0.0,
            // hapax/rare-word estimated — see HMMTaggerModel.json). This path
            // should never be reached in a correctly built binary; it must
            // stay byte-identical to the JSON so a load failure cannot diverge
            // the ports.
            ModelArtifact {
                initial_weights: vec![-643, -1562, -1329],
                emission_weights: vec![
                    // noun
                    vec![-2954, -3606, -5526, -6132, -5978, -3103, -4746, -4260, -3898, -2867, -5621, -270],
                    // verb
                    vec![-4525, -1473, -1011, -4445, -3609, -6317, -7010, -6317, -7010, -4708, -6317, -1075],
                    // other
                    vec![-1125, -3874, -2898, -7241, -4843, -6548, -7241, -7241, -5162, -3528, -2160, -826],
                ],
            }
        })
    })
}
