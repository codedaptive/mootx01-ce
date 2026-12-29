// PollTier.swift
//
// The polling tier PollTierPolicy (PollTierPolicy.swift) moves between.

import Foundation

/// The three polling cadences for the adaptive scheduler.
public enum PollTier: Equatable, Sendable, CustomStringConvertible {
    /// Fast polling — zone recently showed remote or local activity.
    ///
    /// WHY ~20 s: short enough that a user writing on device A sees the
    /// change on device B within one push-poll round (push + ≤20 s poll ≈
    /// sub-30 s end-to-end). Not so short that we hit CloudKit's per-device
    /// zone-change-fetch quota during extended active sessions.
    case fast

    /// Mid polling — activity window elapsed; zone appears to be calming.
    ///
    /// WHY ~90 s: 4.5× less frequent than fast. Gives the zone a chance to
    /// "settle" between bursts of activity without jumping straight to idle
    /// cadence. Represents the "I just finished editing" window.
    case mid

    /// Idle polling — zone is quiet; conserve battery and CloudKit quota.
    ///
    /// WHY ~5 min: battery-friendly background heartbeat aligned with
    /// iCloud Drive's voluntary background sync budget. Keeps the engine
    /// alive for serendipitous catchup without paging the radio unnecessarily.
    case idle

    public var description: String {
        switch self {
        case .fast: return "fast"
        case .mid:  return "mid"
        case .idle: return "idle"
        }
    }
}
