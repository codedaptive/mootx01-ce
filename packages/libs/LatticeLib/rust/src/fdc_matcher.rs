// fdc_matcher.rs — FDC runtime encoder Steps 4–5
//
// FILE SIZE: over 150 lines because the four special-classification tables
// stay here byte-identical, beside the FdcMatcher struct whose private fields
// the impl and the build tests read.
//
// Step 4 (§5.2/§5.3): score[code] += bag[term] for every term shared with the
//                      code's signature (inverted-index single-pass scan).
//                      Empty score -> UNRESOLVED.
// Step 5 (§6):        start at argmax(score) (ties -> lowest code), then walk
//                      down children while a child's bag overlap meets
//                      stop_threshold; return the deepest such code.
//
// `encode` is a pure function of the input text and the pinned artifacts —
// the agreement property.
//
// PERFORMANCE — String→usize term interning:
// The codebook (sig_terms / index / idf) is loaded once at init from the pinned
// FDCSignatures artifact and never mutated. Every term is assigned a dense usize
// id at init (ascending String order → usize-sort == String-sort, preserving all
// deterministic sort operations). The per-call hot path (encode_from_bag →
// score / raw_overlap) then operates on usize-keyed structures, avoiding
// per-lookup String hashing.
//
// SCORING MODES
// FdcMatcher supports four ScoreMode variants:
//   Raw:       Σ_{t∈O} bag[t]                     (direct-init default)
//   Idf:       Σ_{t∈O} bag[t] · idf(t)            (shipped runtime mode via Fdc)
//   Cosine:    (Σ_{t∈O} bag[t]) / sqrt(|sig|)
//   IdfCosine: (Σ_{t∈O} bag[t] · idf(t)) / sqrt(Σ_{t∈sig} idf(t)²)
// where idf(t) = ln(N / df(t)), N = total code signatures, df(t) = # signatures
// containing t. The bag-side norm is dropped (constant across codes for a fixed
// query; cannot change any argmax). Per-signature norms are precomputed at init.
//
// DETERMINISM GUARANTEES
// - argmax tie-break: highest score wins; ties broken by lowest code
//   lexicographically.
// - frame descent tie-break: highest mode score wins; ties broken by lowest
//   code lexicographically.
// - Sorted summation: floating-point addition is non-associative. IDs are
//   assigned in ascending String order so sorting by TermID produces the same
//   sequence as sorting by String, and all f64 sums run over sorted id slices.
// - The descent cutoff (stop_threshold) is compared against the RAW integer
//   overlap, not the normalized score, so it is mode-independent.
// - No HashMap iteration order dependencies: ties are resolved by explicit
//   comparison, not by iteration order.

use crate::fdc_frame::FdcFrame;
use crate::fdc_semantic_ranker::FdcSemanticRanker;
#[cfg(test)]
use crate::fdc_signatures::FdcSignatures;
#[cfg(test)]
use crate::fdc_signatures::FdcSignatureSources;
use crate::lexicon::CanonicalizationLexicon;
use std::collections::HashMap;
#[cfg(test)]
use std::collections::HashSet;
use std::sync::Arc;

// Construction tests and the gated FDC_BUILD_BENCH timing live in a sibling file
// so this module keeps its production code only. It is a child module, so it
// reads the private fields below and the phase functions imported under `#[cfg(test)]`.
#[cfg(test)]
#[path = "fdc_matcher_build_tests.rs"]
mod build_tests;

mod fdc_matcher_impl;
mod score_mode;
mod special_classification;

// Construction phases
//
// `FdcMatcher::new_with_mode_hierarchy_and_semantic` runs M1..M6 in order. Each
// phase is a pure function of its inputs, so the bundle timing in
// `build_tests::fdc_build_bench` can run every phase on its own. The M-labels
// are shared with the Swift port's timing table.
mod build_idf_by_id;
mod build_index_by_id;
mod build_norms;
mod build_sig_term_ids;
mod build_source_term_ids;
mod intern_terms;

pub use score_mode::ScoreMode;

#[cfg(test)]
use build_idf_by_id::build_idf_by_id;
#[cfg(test)]
use build_index_by_id::build_index_by_id;
#[cfg(test)]
use build_norms::build_norms;
#[cfg(test)]
use build_sig_term_ids::build_sig_term_ids;
#[cfg(test)]
use build_source_term_ids::build_source_term_ids;
#[cfg(test)]
use intern_terms::intern_terms;

/// Maximum number of codes that may share the argmax score while still yielding
/// a classifiable result. When more codes than this are tied at the top IDF
/// score, the query bag is dominated by common cross-domain vocabulary (low-IDF
/// terms present in almost every signature). The tie-break (lowest code
/// lexicographically) then selects an arbitrary code, not a semantically
/// grounded one, so the match is returned as UNRESOLVED instead of a
/// confidently-wrong specific code. The honest "unclassified" sentinel is "000".
pub const MAX_TIED_WINNERS_FOR_CLASSIFICATION: usize = 4;

/// Minimum summed IDF from trusted code-owned sources required to certify a
/// displayable heading.
const MINIMUM_TRUSTED_EVIDENCE_SCORE: f64 = 2.5;
const MINIMUM_BRANCH_DOMINANCE_RATIO: f64 = 1.15;

const SHELL_COMMAND_STARTS: &[&str] = &[
    "awk",
    "bash",
    "cargo",
    "chmod",
    "cp",
    "git",
    "grep",
    "jq",
    "mkdir",
    "mv",
    "node",
    "npm",
    "python",
    "python3",
    "rg",
    "rm",
    "sed",
    "set",
    "sh",
    "sqlite3",
    "swift",
    "xcodebuild",
    "yarn",
];

const CODE_LIKE_SIGNALS: &[&str] = &[
    "```",
    "#!/",
    ".git/",
    "index.lock",
    "read_signal",
    " set -",
    "$(",
    "&&",
    "||",
    "==",
    "!=",
    "=>",
    "->",
    "{",
    "}",
    ";",
    "func ",
    "let ",
    "var ",
    "class ",
    "struct ",
    "enum ",
    "import ",
    "return ",
    "const ",
    "function ",
];

const SOURCE_DECLARATION_MODIFIERS: &[&str] = &[
    "fileprivate",
    "final",
    "internal",
    "open",
    "override",
    "private",
    "public",
    "static",
];

const SOURCE_DECLARATION_STARTS: &[&str] = &[
    "class ",
    "const ",
    "enum ",
    "extension ",
    "func ",
    "function ",
    "import ",
    "interface ",
    "let ",
    "protocol ",
    "struct ",
    "typealias ",
    "var ",
];

/// An intern-keyed bag: TermID → count. Used internally for all scoring
/// operations. Built from a ConceptBag in `encode_from_bag` by looking up
/// each term's dense integer id. Terms absent from the codebook have no id
/// and are silently dropped (they cannot match any signature).
type InternedBag = HashMap<usize, usize>;

struct SourceTermIds {
    label: Vec<usize>,
    alias: Vec<usize>,
    title: Vec<usize>,
    article: Vec<usize>,
}

#[derive(Clone)]
struct OwnedEvidence {
    code: String,
    score: f64,
    distinct_terms: usize,
    trusted_terms: usize,
    source_count: usize,
}

pub struct FdcMatcher {
    /// Pinned descent cutoff (cookbook §6.1). The pinned value is 1.
    pub stop_threshold: usize,
    /// Active scoring mode. Default is Raw.
    pub score_mode: ScoreMode,
    /// When true, production classification ranks source-owned evidence and
    /// returns the deepest supported common ancestor instead of allowing
    /// inherited/article recall terms to certify a narrow code.
    pub use_hierarchical_resolution: bool,
    semantic_ranker: Option<Arc<FdcSemanticRanker>>,
    lexicon: CanonicalizationLexicon,
    frame: FdcFrame,

    // Interning table
    //
    // Terms are interned to dense usize ids once at init so encode_from_bag
    // runs usize-keyed lookups instead of String-keyed ones. IDs are assigned in
    // ascending String order → usize-sort == String-sort.
    /// term → dense usize id. IDs are 0-based, contiguous, assigned in
    /// ascending String order.
    term_to_id: HashMap<String, usize>,

    // usize-keyed internal structures (hot path)
    /// code → sorted Vec<TermID>.
    /// The Vec is sorted in ascending TermID order (== ascending String order)
    /// so iteration in TermID order == iteration in String order — required for
    /// deterministic floating-point sums.
    sig_term_ids: HashMap<String, Vec<usize>>,

    /// TermID → ascending list of CodeIndex values (inverted index). Each index
    /// points into `code_names`. Indexed directly by TermID.
    index_by_id: Vec<Vec<usize>>,
    /// CodeIndex → code, in ascending String order.
    code_names: Vec<String>,

    /// TermID → idf value (dense Vec, indexed by TermID). Indexed directly:
    /// `idf_by_id[id]`.
    idf_by_id: Vec<f64>,

    // Code-keyed norm tables
    /// code → sqrt(|sig|) — precomputed for ScoreMode::Cosine.
    sig_norm: HashMap<String, f64>,
    /// code → sqrt(Σ_{t∈sig} idf(t)²) — precomputed for ScoreMode::IdfCosine.
    /// Summed in SORTED TermID order (== sorted String order) for deterministic
    /// f64 results.
    sig_idf_norm: HashMap<String, f64>,

    /// Code-owned source evidence from the source-separated artifact, excluding ancestors.
    source_term_ids: HashMap<String, SourceTermIds>,
    /// IDF computed across code-owned terms only.
    own_idf_by_id: Vec<f64>,
}
