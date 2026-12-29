// SensitivityGrantLedger.swift — sensitivity unlock: daemon-RAM-only
// grant state for the restricted/secret sensitivity tiers.
//
// Two independent tiers of out-of-band sensitivity grants:
//   - restricted ("private"): an on/off grant that resets to OFF at the
//     next LOCAL start-of-day after the moment of grant.
//   - secret: a FIXED 30-minute grant from the moment of approval — not
//     sliding. Renewal requires a fresh approval.
//
// Grants are daemon RAM state only, NEVER persisted. There is no explicit
// "reset on restart" logic here — restart-resets-to-locked falls out of
// construction: a fresh `SensitivityGrantLedger()` starts with both tiers
// ungranted, and exactly one ledger instance is held for the lifetime of
// one serving process: in `mootx01 serve` it is owned by the single
// `ToolDispatcher` constructed in ServeCommand.swift (mirroring
// `SurfacedRecallLedger`'s established pattern — see that file's header
// comment); in the community daemon, which has no `ToolDispatcher`, it is
// owned by the community-only `ARIA_MCPDispatcher`, whose default Community
// recall authority reads it for every verified Community call.
//
// Determinism: every method that needs "now" takes it as an explicit
// parameter. This type never calls Date()/SystemTime internally, per the
// project's engine-determinism doctrine.
//
// `mootx01 lock` calls `lock()`, dropping both tiers immediately regardless
// of their individual expiries. A secret grant does not imply a restricted
// grant or vice versa — `ceilingFilter` treats them independently and picks
// the WIDEST live grant (secret admits everything; restricted admits up to
// and including restricted; neither admits up to elevated, matching
// BitmapEvaluator's existing default).
//
// Each grant call mints a fresh id for its tier; `liveGrant` hands the live
// tier's id to the read-under-grant audit so every audit row names the grant
// it was read under.

import Foundation
import LocusKit

/// Daemon-RAM-only grant ledger for out-of-band sensitivity grants. Thread-safe via Swift actor
/// isolation, matching `SurfacedRecallLedger`'s structural pattern.
actor SensitivityGrantLedger: Sendable {

    private var restrictedGrantedUntil: Date?
    private var secretGrantedUntil: Date?
    private var restrictedGrantID: UUID?
    private var secretGrantID: UUID?

    /// Create a new, fully-locked ledger (both tiers ungranted).
    init() {}

    /// Grant the `restricted` tier. Expires at the next LOCAL midnight
    /// strictly after `now` (out-of-band sensitivity grants: "resets to OFF at the next local
    /// start-of-day"). `calendar` defaults to `.current` (the host's local
    /// calendar/timezone); tests inject a fixed-timezone calendar so the
    /// expiry boundary is deterministic regardless of the machine running
    /// the test.
    func grantRestricted(now: Date, calendar: Calendar = .current) {
        restrictedGrantID = UUID()
        restrictedGrantedUntil = Self.nextLocalMidnight(after: now, calendar: calendar)
    }

    /// Grant the `secret` tier. Expires exactly 30 minutes after `now`,
    /// fixed — a subsequent read under the grant does NOT extend it.
    func grantSecret(now: Date) {
        secretGrantID = UUID()
        secretGrantedUntil = now.addingTimeInterval(30 * 60)
    }

    /// Drop all grants immediately, regardless of individual expiry
    /// (`mootx01 lock`).
    func lock() {
        restrictedGrantedUntil = nil
        secretGrantedUntil = nil
        restrictedGrantID = nil
        secretGrantID = nil
    }

    /// `true` if a live (unexpired) restricted grant exists at `now`.
    /// Fails closed: an absent grant, or one whose expiry is not strictly
    /// after `now`, reports ungranted.
    func isRestrictedGranted(now: Date) -> Bool {
        guard let until = restrictedGrantedUntil else { return false }
        return now < until
    }

    /// `true` if a live (unexpired) secret grant exists at `now`.
    func isSecretGranted(now: Date) -> Bool {
        guard let until = secretGrantedUntil else { return false }
        return now < until
    }

    /// The widest currently-live tier, or `nil` if neither is granted.
    /// Secret is checked first because it is the wider tier (implies
    /// visibility of restricted content too, because each grant is a ceiling).
    func liveTier(now: Date) -> SensitivityTier? {
        if isSecretGranted(now: now) { return .secret }
        if isRestrictedGranted(now: now) { return .restricted }
        return nil
    }

    /// The widest live grant's ceiling and the id minted when it was granted,
    /// or `nil` when neither tier is granted. The ceiling is always
    /// `ceilingSensitivity(now:)`; an expired tier's id is never returned.
    func liveGrant(now: Date) -> (ceiling: AdjectiveSensitivity, grantID: UUID)? {
        if isSecretGranted(now: now), let secretGrantID { return (.secret, secretGrantID) }
        if isRestrictedGranted(now: now), let restrictedGrantID { return (.restricted, restrictedGrantID) }
        return nil
    }

    /// The live tier and its expiry date, or `nil` if neither tier is granted.
    ///
    /// `expiresAt` is the instant the grant expires (exclusive: the grant is
    /// live while `now < expiresAt`). Callers that surface this to a UI or API
    /// response should format `expiresAt` as ISO8601 so the recipient can compute
    /// the remaining window without relying on the daemon's clock directly.
    ///
    /// This is the safe read surface for `/api/control/grants` — the caller
    /// does not need to know how restricted vs. secret expiry is stored.
    func grantStateSnapshot(now: Date) -> (tier: SensitivityTier, expiresAt: Date)? {
        if isSecretGranted(now: now), let until = secretGrantedUntil {
            return (.secret, until)
        }
        if isRestrictedGranted(now: now), let until = restrictedGrantedUntil {
            return (.restricted, until)
        }
        return nil
    }

    /// The start of the calendar day strictly after `now`, in `calendar`.
    /// `now` at exactly local midnight still advances a full day forward
    /// (a grant issued at 00:00:00.000 lasts the full following day, not
    /// zero seconds) because `startOfDay(for:)` returns that same instant
    /// and this function always adds one more day on top.
    private static func nextLocalMidnight(after now: Date, calendar: Calendar) -> Date {
        let startOfToday = calendar.startOfDay(for: now)
        return calendar.date(byAdding: .day, value: 1, to: startOfToday)
            ?? now.addingTimeInterval(86_400) // pathological calendar fallback
    }
}
