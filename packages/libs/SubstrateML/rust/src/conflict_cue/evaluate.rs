//! `evaluate`: the four-cue pairwise conflict screen.

use crate::shingle_similarity;

use super::has_marker::has_marker;
use super::negation_count::negation_count;
use super::strip_negation::strip_negation;
use super::thresholds::{
    WORD_EXCLUSION_BAND_WIDTH, WORD_EXCLUSION_CEILING, WORD_EXCLUSION_MIN_ANCHOR_FRACTION,
    WORD_EXCLUSION_MIN_ANCHOR_TOKENS,
};
use super::{tokenize, ConflictCueKind, ConflictCueResult, BORDERLINE_THRESHOLD};

/// Evaluate the conflict screen over two content strings. Returns the
/// strongest cue found (value divergence → negation asymmetry → marker
/// revision) with its score, or `None` with score 0.
pub fn evaluate(a: &str, b: &str) -> ConflictCueResult {
    let tokens_a = tokenize(a);
    let tokens_b = tokenize(b);
    if tokens_a.is_empty() || tokens_b.is_empty() || tokens_a == tokens_b {
        return ConflictCueResult { kind: ConflictCueKind::None, score: 0.0 };
    }

    // ── Cue 1: value divergence ──────────────────────────────────────
    if tokens_a.len() == tokens_b.len() && tokens_a.len() >= 4 {
        let mut diffs = 0usize;
        let mut all_diffs_are_values = true;
        for (ta, tb) in tokens_a.iter().zip(tokens_b.iter()) {
            if ta != tb {
                diffs += 1;
                let both_carry_digit = ta.chars().any(|c| c.is_ascii_digit())
                    && tb.chars().any(|c| c.is_ascii_digit());
                if !both_carry_digit {
                    all_diffs_are_values = false;
                }
            }
        }
        if diffs > 0 && all_diffs_are_values {
            let score = (tokens_a.len() - diffs) as f32 / tokens_a.len() as f32;
            return ConflictCueResult { kind: ConflictCueKind::ValueDivergence, score };
        }
    }

    // Underlying-claim similarity with negation cues stripped.
    let stripped_a = strip_negation(&tokens_a).join(" ");
    let stripped_b = strip_negation(&tokens_b).join(" ");
    let claim_similarity = shingle_similarity::similarity(&stripped_a, &stripped_b);

    // ── Cue 2: negation asymmetry ────────────────────────────────────
    let negated_a = negation_count(&tokens_a) > 0;
    let negated_b = negation_count(&tokens_b) > 0;
    if negated_a != negated_b && claim_similarity >= BORDERLINE_THRESHOLD {
        return ConflictCueResult { kind: ConflictCueKind::NegationAsymmetry, score: claim_similarity };
    }

    // ── Cue 3: revision marker ───────────────────────────────────────
    let marker_a = has_marker(&tokens_a);
    let marker_b = has_marker(&tokens_b);
    if marker_a != marker_b && claim_similarity >= BORDERLINE_THRESHOLD {
        return ConflictCueResult { kind: ConflictCueKind::MarkerRevision, score: claim_similarity };
    }

    // ── Cue 4: word exclusion ────────────────────────────────────────
    // The weakest cue runs only when cues 1-3 all decline, so it never
    // changes a result they return. Guards: negation/marker
    // asymmetry stays with cues 2/3 (declined pairs stay none rather
    // than downgrading); digit-bearing tails on BOTH sides are value
    // territory (digit-vs-digit diffs belong to ValueDivergence, and
    // the pure-digit "sarah chen 3" vs "sarah chen 7" shape is a
    // cross-ENTITY difference — the known false-positive class); the
    // shared anchor must be substantial so unrelated sentences score
    // none.
    if negated_a == negated_b && marker_a == marker_b {
        // Shared leading token run — the subject/predicate anchor.
        let mut anchor = 0usize;
        while anchor < tokens_a.len()
            && anchor < tokens_b.len()
            && tokens_a[anchor] == tokens_b[anchor]
        {
            anchor += 1;
        }
        let tail_a = &tokens_a[anchor..];
        let tail_b = &tokens_b[anchor..];
        // Both value phrases must exist: a pure prefix/extension pair
        // ("… in paris" vs "… in paris anymore") is not an exclusion.
        if anchor >= WORD_EXCLUSION_MIN_ANCHOR_TOKENS && !tail_a.is_empty() && !tail_b.is_empty() {
            let tail_a_carries_digit =
                tail_a.iter().any(|t| t.chars().any(|c| c.is_ascii_digit()));
            let tail_b_carries_digit =
                tail_b.iter().any(|t| t.chars().any(|c| c.is_ascii_digit()));
            if !(tail_a_carries_digit && tail_b_carries_digit) {
                // Anchor overlap vs divergence: fraction of the LONGER
                // stream covered by the shared anchor, so a long
                // unmatched tail on either side dilutes it.
                let total = tokens_a.len().max(tokens_b.len());
                let anchor_fraction = anchor as f32 / total as f32;
                if anchor_fraction >= WORD_EXCLUSION_MIN_ANCHOR_FRACTION {
                    // Map the anchor fraction into the borderline band
                    // and clamp: the score can NEVER reach
                    // STRONG_THRESHOLD — "maybe?" is enforced
                    // structurally, not by tuning.
                    let raw = BORDERLINE_THRESHOLD + WORD_EXCLUSION_BAND_WIDTH * anchor_fraction;
                    let score = raw.min(WORD_EXCLUSION_CEILING);
                    return ConflictCueResult { kind: ConflictCueKind::WordExclusion, score };
                }
            }
        }
    }

    ConflictCueResult { kind: ConflictCueKind::None, score: 0.0 }
}
