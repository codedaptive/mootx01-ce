// PollTierPolicy.swift
//
// Pure adaptive tier decision table for the CloudKit inbound poll scheduler.
//
// WHY POLLING IS THE CORRECTNESS PATH:
// The resident process is a launchd service and cannot hold an APNs entitlement
// without a running host app. CKRecordZoneSubscription silent-push wakeups are
// therefore optional latency accelerators, not the inbound delivery guarantee.
// Polling is the guarantee. This tier table keeps polling battery-friendly
// when the zone is quiet and responsive when it is not.
//
// DESIGN PRINCIPLE — PURE TABLE:
// This struct contains no OS time calls. It accepts `nowMs` (Int64 milliseconds
// since Unix epoch) as a parameter so the full transition table is testable with
// injected times. The scheduler (AdaptivePollScheduler) owns the clock and feeds
// nowMs here.
//
// TIER TRANSITIONS:
//   recordNonEmptyPull(nowMs:)
//     → tier = fast, stamp lastActivityMs
//       (remote zone had changes; stay close)
//   recordNudge(nowMs:)
//     → tier = fast, stamp lastActivityMs
//       (external accelerator: local write debounce, APNs hint, IPC wakeup)
//   recordEmptyPull(nowMs:) when within activityWindowMs of lastActivityMs
//     → hold fast  (zone may still be active; we just missed a write this cycle)
//   recordEmptyPull(nowMs:) outside window:
//     fast → mid    (zone going quiet; begin decaying)
//     mid  → idle   (zone clearly quiet; conserve battery/network)
//     idle → idle   (already at floor)
//
// SPEC: CONVERGENCEKIT_SPEC.md § 5 B-11 (convergence loop).
// INTERFACE: CONVERGENCEKIT_INTERFACE.md § 2 AdaptivePollScheduler + nudge().

import Foundation

// MARK: - PollTierPolicy

/// Pure adaptive tier decision table for the inbound poll scheduler.
///
/// All mutation methods accept `nowMs` (milliseconds since Unix epoch) as an
/// explicit parameter so transitions are deterministically testable without OS
/// time calls. The scheduler drives this struct — it owns the clock.
///
/// Callers:
///   - `AdaptivePollScheduler` (ConvergenceKitCloudKit) — runs the poll loop.
///   - Unit tests — drive the table directly with synthetic timestamps.
public struct PollTierPolicy: Sendable {

    // MARK: - Init

    /// Create a fresh policy at cold-start defaults (idle tier, no prior activity).
    public init() {}

    // MARK: - Mutable state

    /// Current polling tier. Starts at idle (cold-start assumption).
    ///
    /// WHY start idle: on first launch we have no evidence of zone activity.
    /// Starting fast would burn quota on cold installs. The first non-empty pull
    /// immediately promotes to fast, and nudge() also promotes immediately, so
    /// latency on first use is bounded by at most one idle-tier interval.
    public private(set) var tier: PollTier = .idle

    /// Wall time (ms) of the most recent activity signal: non-empty pull or nudge.
    ///
    /// Nil means no activity has been observed since the scheduler started.
    /// Used by `recordEmptyPull` to decide whether to hold fast or decay.
    public private(set) var lastActivityMs: Int64? = nil

    // MARK: - Activity recording

    /// Record a non-empty pull cycle: the remote zone had one or more changes.
    ///
    /// Resets tier to fast and stamps the activity timestamp. Both a single
    /// pulled record and a large batch count equally — what matters is that the
    /// zone was live, not how much changed.
    public mutating func recordNonEmptyPull(nowMs: Int64) {
        tier = .fast
        lastActivityMs = nowMs
    }

    /// Record an empty pull cycle: the zone had no changes this fetch.
    ///
    /// If the last activity falls within `activityWindowMs`, the tier holds
    /// fast — the zone may still be active and the write simply arrived after
    /// this fetch's observation window closed.
    ///
    /// Once outside the window, each empty pull decays the tier one step.
    /// One-step-at-a-time decay (fast→mid→idle) gives the zone a chance to
    /// produce another non-empty pull before reaching idle cadence, avoiding
    /// abrupt responsiveness cliffs when a user pauses for a moment between edits.
    public mutating func recordEmptyPull(nowMs: Int64) {
        // Within activity window: zone may still be active; hold fast.
        if let last = lastActivityMs,
           (nowMs - last) < Self.activityWindowMs {
            tier = .fast  // explicitly hold (no decay)
            return
        }
        // Outside window: one step toward idle.
        switch tier {
        case .fast: tier = .mid
        case .mid:  tier = .idle
        case .idle: break  // floor — no further decay
        }
    }

    /// Record a nudge signal: an external accelerator fired (local write, APNs
    /// hint, or IPC wakeup).
    ///
    /// Behaves identically to `recordNonEmptyPull`: resets to fast and stamps
    /// the activity timestamp. The pull that immediately follows the nudge may
    /// itself be empty (the remote device's push hasn't arrived yet), but the
    /// activity timestamp keeps the tier fast for the window period so the
    /// scheduler stays responsive while the write propagates.
    ///
    /// WHY treat nudge as activity: a nudge means "something interesting just
    /// happened." The caller should be optimistic that remote changes will arrive
    /// soon — fast polling for the next 2 minutes is the right posture.
    public mutating func recordNudge(nowMs: Int64) {
        tier = .fast
        lastActivityMs = nowMs
    }
}
