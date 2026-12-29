// 4800 hours is 200 days: activity that old or older reads 0. The log scale
// spreads the last hours and days apart.
const SPAN_HOURS = 4800;

// Recency in [0, 1] of lastActiveMs against nowMs (the snapshot's own clock,
// its generatedTs): 1 at or after now, 0 at 200 days old or when either time
// is not finite.
export function atlasRecency(lastActiveMs, nowMs) {
  if (!Number.isFinite(lastActiveMs) || !Number.isFinite(nowMs)) return 0;
  const ageMs = nowMs - lastActiveMs;
  if (ageMs <= 0) return 1;
  const value = 1 - Math.log1p(ageMs / 3600000) / Math.log1p(SPAN_HOURS);
  return Math.max(0, Math.min(1, value));
}
