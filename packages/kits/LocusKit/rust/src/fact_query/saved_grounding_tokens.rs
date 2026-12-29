use super::*;

/// The grounding tokens of `text`: maximal runs of `char::is_alphanumeric`
/// scalars, each lowercased with `str::to_lowercase`. This matches
/// FactExtractionKit's `grounding_tokens` exactly (Locus cannot depend on the
/// extraction Kit), and is held to its shared fixture
/// `FactExtractionKit/Tests/Conformance/grounding_tokens_v1.json`, which both ports run.
/// The Swift query copy (`groundingTokens` in `KGSourceAttributionProof+GroundingTokens.swift`) also runs
/// that fixture (LOCUSKIT_SPEC § Canonical fact enumeration and source history).
pub(super) fn saved_grounding_tokens(text:&str)->BTreeSet<String> {
    text.split(|c:char|!c.is_alphanumeric()).filter(|t|!t.is_empty()).map(str::to_lowercase).collect()
}
