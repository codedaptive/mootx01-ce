//! `next_local_midnight_ms`: the restricted tier's expiry, the next local
//! midnight resolved against a zone rule.

use super::ZoneOffsetRule;

/// The instant at which the next LOCAL day begins, strictly after `now_ms`,
/// in epoch-milliseconds, resolved against `zone`.
///
/// Day arithmetic is only valid on the local wall clock; converting a wall
/// clock back to an instant is the part that needs the zone, and it needs the
/// offset in effect AT THE BOUNDARY, not the one in effect at `now_ms`. Those
/// differ whenever a DST transition falls between the two, which is why the
/// zone is consulted per-instant rather than sampled once.
///
/// `now_ms` at exactly local midnight still advances a full day forward (a
/// grant issued at 00:00:00.000 lasts the following day, not zero seconds).
///
/// Edge behaviour is FAIL-CLOSED, and matches Foundation's `Calendar.startOfDay`
/// for the same zones and instants, because a security boundary must not differ
/// between the Swift and Rust ports:
///
/// - **Ambiguous** midnight — a fall-back that rewinds across 00:00, so local
///   midnight happens twice (`America/Havana`, first Sunday of November,
///   01:00 CDT → 00:00 CST): the EARLIER of the two instants. Expiring an
///   hour early is acceptable; expiring an hour late is the defect.
/// - **Nonexistent** midnight — a spring-forward that skips 00:00
///   (`America/Havana` in March, clocks jump 00:00 → 01:00): the first instant
///   that exists on the new local day, which is the transition itself.
///
/// Both follow from one rule: the EARLIEST instant whose local wall clock
/// reads at or after the target midnight.
pub(super) fn next_local_midnight_ms(now_ms: i64, zone: ZoneOffsetRule) -> i64 {
    const SECS_PER_DAY: i64 = 86_400;

    // "Naive" seconds = a local clock reading counted as though it were UTC.
    // Flooring to a day boundary is meaningful only in this space.
    let now_secs = now_ms.div_euclid(1_000);
    let offset_at_now = zone(now_secs);
    let local_now = now_secs + offset_at_now;
    let target_naive = local_now.div_euclid(SECS_PER_DAY) * SECS_PER_DAY + SECS_PER_DAY;

    // Resolve that wall clock back to real instants. `t = target - zone(t)` is
    // a fixed point; iterating from the offset at `now` reaches it in one step
    // when no transition intervenes, and surfaces the second candidate when
    // one does. Three iterations is enough to see both sides of a single
    // transition and terminate — a zone cannot change offset twice inside the
    // few hours these candidates span.
    let mut candidates: Vec<i64> = Vec::with_capacity(2);
    let mut offset = offset_at_now;
    for _ in 0..3 {
        let candidate = target_naive - offset;
        if !candidates.contains(&candidate) {
            candidates.push(candidate);
        }
        let resolved = zone(candidate);
        if resolved == offset {
            break;
        }
        offset = resolved;
    }

    // An instant is a genuine occurrence of the target wall clock when the
    // zone maps it back to exactly that reading.
    let reads_as = |t: i64| t + zone(t);
    if let Some(earliest) = candidates
        .iter()
        .copied()
        .filter(|&t| reads_as(t) == target_naive)
        .min()
    {
        // Normal case: exactly one occurrence. Ambiguous case: `now` precedes
        // the rewind, so the iteration lands on the earlier occurrence — the
        // `min` also holds the rule if both are ever surfaced at once.
        return earliest * 1_000;
    }

    // No instant carries that wall clock, so local midnight is skipped in this
    // zone: the answer is the transition instant, the first moment of the new
    // local day. Bracket it between the candidate still reading as the old day
    // and the one already reading past midnight, then bisect. Exactly one
    // transition lies inside that bracket, so "reads at or after midnight" is
    // monotone across it.
    let below = candidates
        .iter()
        .copied()
        .filter(|&t| reads_as(t) < target_naive)
        .max();
    let above = candidates
        .iter()
        .copied()
        .filter(|&t| reads_as(t) > target_naive)
        .min();
    // Both sides are always present on a real zone: a skipped midnight needs
    // two offsets, which puts one candidate on each side, and a single-candidate
    // resolution is always an exact occurrence already returned above. If that
    // ever fails to hold, do NOT bisect over an invented bracket — a bracket
    // that does not contain the transition can only be resolved LATE, which is
    // the one direction this function must never fail in. Fall closed on the
    // earliest candidate instead.
    let (Some(mut lo), Some(mut hi)) = (below, above) else {
        return candidates.iter().copied().min().unwrap_or(now_secs) * 1_000;
    };
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if reads_as(mid) >= target_naive {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi * 1_000
}
