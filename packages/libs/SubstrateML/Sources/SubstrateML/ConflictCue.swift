// ConflictCue.swift
//
// Deterministic pairwise text-conflict screen — the substrate-owned
// primitive behind the contradiction hunter (dreaming's content-driven
// phase and the `moot_hunt_contradictions` sweep).
//
// Given two content strings, answer: do these look like the SAME claim
// in tension — one negating, contradicting, or superseding the other?
// The screen runs on candidate pairs the vector index already found to
// be semantically close, so its job is precision, not recall: fire only
// on cheap, explainable lexical evidence and leave paraphrased
// contradictions to the BYOAI client's judgment (the borderline band).
//
// FOUR CUES, checked strongest-first:
//
//   1. valueDivergence — the two token streams are the same template
//      differing ONLY in value-bearing positions (tokens containing a
//      digit): "meeting at 3pm" vs "meeting at 5pm", "timeout is 30s"
//      vs "timeout is 90s", "shipped in 1.0.29" vs "shipped in 1.0.30".
//      Same sentence shape + different values is the highest-precision
//      contradiction signal available lexically.
//
//   2. negationAsymmetry — the two strings say substantially the same
//      thing (high shingle similarity AFTER negation cues are removed)
//      but exactly one side carries a negation cue: "X lives in Paris"
//      vs "X does not live in Paris", "the flag is enabled" vs "the
//      flag is no longer enabled".
//
//   3. markerRevision — one side carries an explicit revision/
//      supersession marker (deprecated, superseded, replaced, instead
//      of, moved to, ...) over substantially similar content: "use the
//      staging endpoint" vs "the staging endpoint is deprecated".
//
//   4. wordExclusion — the weakest cue, checked ONLY when cues 1-3 all
//      declined the pair: a shared leading token run (the subject/
//      predicate anchor) followed by word-valued (digit-free) divergent
//      tails on BOTH sides: "Riley Nakamura works at Acme Robotics" vs
//      "Riley Nakamura works at Northwind Analytics". Its score is
//      structurally clamped below `strongThreshold`, so it only ever
//      surfaces borderline candidates for the BYOAI client — it can
//      never auto-propose a tunnel.
//
// DETERMINISM AND CONFORMANCE. Pure function of the two input strings —
// no locale-sensitive transforms beyond ASCII-safe lowercasing, no
// stemming, no randomness, no clock. Scores derive from
// `ShingleSimilarity` (conformance-gated to f32 bit-identity) and integer
// ratios, so results are bit-identical.
//
// TOKENIZER CONTRACT: lowercase the input,
// then a token is a maximal run of [a-z0-9.]; leading/trailing '.' are
// trimmed from each token (so "paris." → "paris" but "1.0.30" stays
// whole). Tokens that become empty after trimming are dropped.
//
// Used by:
//   GeniusLocusKit ContradictionScoutSignal — dreaming's content phase
//   AriaMcpKit moot_hunt_contradictions — the on-demand sweep

import Foundation

/// Deterministic pairwise text-conflict screen. See the file header for
/// the cue taxonomy and the tokenizer contract.
public enum ConflictCue {

    /// Score at or above which a cue is STRONG evidence — the hunter
    /// auto-proposes a `contradicts` tunnel (lifecycle `.proposed`, still
    /// user-reviewable; this is a proposal threshold, not a verdict).
    public static let strongThreshold: Float = 0.70

    /// Score at or above which (but below `strongThreshold`) a cue is
    /// BORDERLINE — surfaced as a candidate pair for the BYOAI client to
    /// adjudicate, never auto-proposed.
    public static let borderlineThreshold: Float = 0.45

    /// Ceiling for `wordExclusion` scores — one hundredth below
    /// `strongThreshold` so the cue can NEVER cross into auto-propose
    /// territory. The clamp is structural enforcement of "maybe?", not
    /// a tuning knob.
    static let wordExclusionCeiling: Float = 0.69

    /// Width of the `wordExclusion` scoring band above
    /// `borderlineThreshold`. Deliberately 0.24 (not the full 0.25 gap
    /// to `strongThreshold`) so that even a hypothetical anchor
    /// fraction of 1.0 lands exactly on `wordExclusionCeiling`, still
    /// below `strongThreshold`.
    static let wordExclusionBandWidth: Float = 0.24

    /// Minimum shared leading tokens for a substantial anchor. Two
    /// tokens ("riley nakamura", "the flag") is the smallest run that
    /// plausibly names a subject; a single shared leading token ("the",
    /// "bob") is too weak to anchor an exclusion claim.
    static let wordExclusionMinAnchorTokens: Int = 2

    /// Minimum fraction of the LONGER token stream the shared anchor
    /// must cover. 0.5 admits the "<entity> is a staff engineer" shape
    /// (3-token anchor over 6 tokens) while rejecting sentences that
    /// merely open with the same couple of words and then diverge into
    /// unrelated content.
    static let wordExclusionMinAnchorFraction: Float = 0.5
}
