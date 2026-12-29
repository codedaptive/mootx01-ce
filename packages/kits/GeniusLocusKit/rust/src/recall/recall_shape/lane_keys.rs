// RecallShape lane keys: the dense and `signal:` key constants and the preset roster.

use super::RecallShape;

impl RecallShape {
    // ----- Named preset roster -----

    /// The per-signal DENSE lane key for a held embedding provider, by its
    /// `model_id`. These are the exact `model_id` strings the CorpusKit providers
    /// ship (`dense:<model_id>`); the roster targets them by these constants so a
    /// typo surfaces at compile time, not as a silent no-op.
    pub const DENSE_RANDOM_INDEXING: &'static str = "dense:random-indexing-v1";
    /// The span rerank encoder lane, keyed by the floor model's registry id
    /// (contract sheet §1: `<model>-w<window_words>`). The stage reads the key
    /// for whichever model is ACTIVE via `dense_key_for_model`; this constant is
    /// the floor model's spelling for presets and docs.
    pub const DENSE_ENCODER: &'static str = "dense:minilm-l6-v2-w60";
    /// The span column switch (contract sheet §8): `0` leaves the column unscored,
    /// any other value runs it. Not a scoring column — it has no budget slice
    /// and never redistributes.
    pub const SIGNAL_ENCODER: &'static str = "signal:encoder";
    /// The fact-vector recall signal's stage switch, keyed by the signal id
    /// `facts.vectors`. Like `SIGNAL_ENCODER` it is a stage switch, not a
    /// scoring column: no budget slice, never redistributes, not a
    /// `SignalColumn`; default weight 1.0. No recall stage reads it yet: its
    /// consumer is the recall signal registry, which is not built.
    pub const SIGNAL_FACTS: &'static str = "signal:facts";

    /// The lane key for a model id: `"dense:<model_id>"`. One spelling for the
    /// dense consensus fold and the span rerank weight alike.
    pub fn dense_key_for_model(model_id: &str) -> String {
        format!("dense:{model_id}")
    }
    /// Latent-Semantic-Analysis provider dense lane key (always-on).
    pub const DENSE_LSA: &'static str = "dense:lsa-v1";
    /// The distributional dense lane keys in stable order: RI and LSA, both
    /// always-on.
    pub const DENSE_SIGNALS: [&'static str; 2] = [Self::DENSE_RANDOM_INDEXING, Self::DENSE_LSA];


    /// Default preset roster (35 names): RI, LSA, and all whole-record float
    /// presets are always active.
    pub const PRESET_NAMES: [&'static str; 35] = [
        "balanced",
        "precise",
        "conceptual",
        "broad",
        "lexical",
        "jaccard",
        "float-l2",
        "float-dot",
        "matrix_decayed",
        "not_lexical",
        "associative",
        "consensus",
        "ri_forward",
        "fast",
        "structural",
        "temporal",
        "connection",
        "field",
        "preference",
        "anti_redundant",
        "anti_redundant_ri",
        "lsa_forward",
        "anti_redundant_lsa",
        "session_hybrid",
        "temporal_connection",
        "field_preference",
        "no_locus",
        "no_field_fit",
        "no_matrix",
        "no_graph",
        "no_preference",
        "no_agreement",
        "no_bm25",
        "no_vector",
        "no_encoder",
    ];


    pub const SIGNAL_LOCUS: &'static str = "signal:locus";
    /// BM25 column budget key.
    pub const SIGNAL_BM25: &'static str = "signal:bm25";
    /// Vector budget key (Hamming + dense share it).
    pub const SIGNAL_VECTOR: &'static str = "signal:vector";
    /// Span column budget key (the span encoder's best span cosine). Distinct
    /// from `SIGNAL_ENCODER`, which switches the column's scoring off.
    pub const SIGNAL_SPAN: &'static str = "signal:span";
    /// Cross column budget key (the pair classifier's best logit).
    pub const SIGNAL_CROSS: &'static str = "signal:cross";
    /// Field-fit column budget key.
    pub const SIGNAL_FIELD_FIT: &'static str = "signal:fieldFit";
    /// Matrix budget key (coOccurrence + temporal share it).
    pub const SIGNAL_MATRIX: &'static str = "signal:matrix";
    /// Graph column budget key.
    pub const SIGNAL_GRAPH: &'static str = "signal:graph";
    /// Preference column budget key.
    pub const SIGNAL_PREFERENCE: &'static str = "signal:preference";
    /// Fixed signal-agreement bonus key.
    pub const SIGNAL_AGREEMENT: &'static str = "signal:agreement";
}
