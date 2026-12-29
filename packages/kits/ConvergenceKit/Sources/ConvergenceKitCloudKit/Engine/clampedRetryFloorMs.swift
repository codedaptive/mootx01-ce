// clampedRetryFloorMs.swift
//
// Bounds a retry floor in milliseconds before integer conversion; used by the
// poll scheduler's backoff and the push path's retry hints.

import ConvergenceKit

/// Bound a retry floor, in milliseconds, before integer conversion.
/// Callers pass a non-negative value, because a finite value below Int64.min
/// would trap in the conversion. The push path drops NaN and non-positive
/// hints; the poll path's RetryPolicy delay is never negative. Zero is a valid
/// poll backoff. Non-finite values, and values at or over the cap, return
/// PollTierPolicy.idleIntervalMs (300 s).
func clampedRetryFloorMs(_ ms: Double) -> Int64 {
    if !ms.isFinite || ms >= Double(PollTierPolicy.idleIntervalMs) {
        return PollTierPolicy.idleIntervalMs
    }
    return Int64(ms)
}
