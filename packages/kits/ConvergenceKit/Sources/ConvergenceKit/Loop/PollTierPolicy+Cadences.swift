// PollTierPolicy+Cadences.swift
//
// The tier poll intervals, the activity window, and the interval query
// that maps the current tier to its interval.

import Foundation

extension PollTierPolicy {

    // MARK: - Tier cadences (named constants)

    /// Fast-tier poll interval: 20 seconds.
    ///
    /// WHY 20 s: one fast-tier interval adds at most 20 s to end-to-end
    /// latency between a push on device A and a pull on device B. This is
    /// below the perceptible "is sync broken?" threshold (~30 s) while
    /// staying well within CloudKit's recommended per-device quota
    /// (~400 zone-change fetches/day = one every ~3.6 min; fast tier fires
    /// only during active use windows, not around the clock).
    public static let fastIntervalMs: Int64 = 20_000   // 20 s

    /// Mid-tier poll interval: 90 seconds.
    ///
    /// WHY 90 s: a 4.5× step from fast reduces background traffic materially
    /// while remaining short enough to catch changes within 90 s — acceptable
    /// for a zone that appears to be quieting down between write bursts.
    public static let midIntervalMs:  Int64 = 90_000   // 90 s

    /// Idle-tier poll interval: 5 minutes.
    ///
    /// WHY 5 min: minimum viable heartbeat for a background process. Matches
    /// iCloud Drive's voluntary background sync budget for non-critical paths.
    /// A user resuming after an idle period will see at most 5 min of staleness
    /// before the first pull; the first non-empty pull immediately promotes
    /// back to fast tier.
    public static let idleIntervalMs: Int64 = 300_000  // 5 min

    // MARK: - Activity window

    /// How long after last observed activity the scheduler holds fast tier
    /// before starting to decay on empty pulls: 2 minutes.
    ///
    /// WHY 2 min: covers six fast-tier intervals (6 × 20 s) with generous
    /// headroom for network jitter, push lag, and scheduler wake-time variance.
    /// Without this window, the first empty poll after activity would trigger a
    /// fast→mid decay even if the remote device is still actively writing between
    /// polls — causing oscillation where the tier flip-flops on every cycle.
    public static let activityWindowMs: Int64 = 120_000 // 2 min

    // MARK: - Interval query

    /// Milliseconds the scheduler should sleep before the next pull attempt
    /// for the current tier.
    public var nextIntervalMs: Int64 {
        switch tier {
        case .fast: return Self.fastIntervalMs
        case .mid:  return Self.midIntervalMs
        case .idle: return Self.idleIntervalMs
        }
    }
}
