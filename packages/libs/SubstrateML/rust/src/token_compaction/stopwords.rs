// token_compaction/stopwords.rs
//
// `STOPWORDS`: Single-word drops (rule 2), matched against the lowercase word core.

/// Single-word drops (rule 2), matched against the lowercase word core.
/// MUST stay identical across implementations.
pub(super) const STOPWORDS: &[&str] = &[
    // articles
    "a", "an", "the",
    // intensifier fillers
    "really", "very", "quite", "actually", "basically", "literally",
    "honestly", "frankly",
    // discourse
    "anyway",
    // pleasantries
    "please",
    // bare present copulas
    "is", "are", "am",
];
