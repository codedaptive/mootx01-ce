/// How long a score may wait for admission and run, in milliseconds: a judge's
/// first score loads its model, so this is longer than a finder member's.
pub const SCORE_MILLIS: i64 = 600_000;
