//! The screen's score thresholds and the `WordExclusion` limits, read
//! together as one table (S-537).

/// Score at or above which a cue is STRONG evidence — the hunter
/// auto-proposes a `contradicts` tunnel (lifecycle `Proposed`, still
/// user-reviewable).
pub const STRONG_THRESHOLD: f32 = 0.70;

/// Score at or above which (but below `STRONG_THRESHOLD`) a cue is
/// BORDERLINE — surfaced for the BYOAI client to adjudicate, never
/// auto-proposed.
pub const BORDERLINE_THRESHOLD: f32 = 0.45;

/// Ceiling for `WordExclusion` scores — one hundredth below
/// `STRONG_THRESHOLD` so the cue can NEVER cross into auto-propose
/// territory. Structural enforcement of "maybe?", not a tuning knob.
pub(super) const WORD_EXCLUSION_CEILING: f32 = 0.69;

/// Width of the `WordExclusion` scoring band above
/// `BORDERLINE_THRESHOLD`. Deliberately 0.24 (not the full 0.25 gap to
/// `STRONG_THRESHOLD`) so even a hypothetical anchor fraction of 1.0
/// lands exactly on `WORD_EXCLUSION_CEILING`, still below
/// `STRONG_THRESHOLD`.
pub(super) const WORD_EXCLUSION_BAND_WIDTH: f32 = 0.24;

/// Minimum shared leading tokens for a substantial anchor. Two tokens
/// ("riley nakamura", "the flag") is the smallest run that plausibly
/// names a subject; one shared leading token is too weak.
pub(super) const WORD_EXCLUSION_MIN_ANCHOR_TOKENS: usize = 2;

/// Minimum fraction of the LONGER token stream the shared anchor must
/// cover. 0.5 admits the "<entity> is a staff engineer" shape (3-token
/// anchor over 6 tokens) while rejecting sentences that merely open
/// with the same couple of words.
pub(super) const WORD_EXCLUSION_MIN_ANCHOR_FRACTION: f32 = 0.5;
