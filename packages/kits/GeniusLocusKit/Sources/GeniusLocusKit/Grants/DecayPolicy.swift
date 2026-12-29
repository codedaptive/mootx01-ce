import Foundation
import SubstrateML

/// Parameters of the mode-4 time-aging custody policy.
///
/// A grant under `CustodyMode.timeAging` exposes a content level that
/// attenuates over time. The effective level at instant `now` is
///
///     effective = max(floor, round(baseLevel * 0.5^(elapsed / halfLifeSeconds)))
///
/// where `elapsed = max(0, now - startedAt)` and `baseLevel` is the grant's
/// persisted `contentLevel`. The half-life form mirrors the matrix-calibration
/// decay (math treatise §8): the multiplicative factor `0.5^(elapsed/halfLife)`
/// halves the surviving capability every `halfLifeSeconds`. The fraction is
/// computed in `Double` but the result is rounded to an integer content level
/// so the discrete value is identical on every platform for identical inputs.
///
/// `floor` is the minimum content level the grant decays toward — the residual
/// capability that never ages away. A grant whose effective level reaches `0`
/// (only possible when `floor == 0`) is treated as fully decayed and refused on
/// the recall path. A positive `floor` keeps the grant usable indefinitely at
/// the floor level.
public struct DecayPolicy: Sendable, Codable, Equatable {
    /// Default half-life for a legacy mode-4 row with no persisted decay
    /// fields: 30 days in seconds. Chosen to match the matrix-calibration
    /// decay default (math treatise §8, `halfLifeDays = 30.0`) so the one
    /// decay constant the substrate documents is reused rather than invented.
    public static let defaultHalfLifeSeconds = 30 * 24 * 60 * 60

    /// Half-life of the capability in whole seconds. Every `halfLifeSeconds`
    /// of elapsed time halves the surviving (above-floor) content level.
    /// Must be positive; a non-positive value is clamped to 1 second by the
    /// effective-level math so the formula never divides by zero.
    public let halfLifeSeconds: Int

    /// The instant decay is measured from. Persisted explicitly so the decay
    /// clock is independent of the grant's `issuedAt`; a legacy row with no
    /// decay fields documents `startedAt = issuedAt` (see `GrantStore`).
    public let startedAt: Date

    /// The minimum content level the grant decays toward. `0` means the grant
    /// can decay to no access (and is refused once it reaches the floor); a
    /// positive value is a permanent residual capability.
    public let floor: Int

    public init(halfLifeSeconds: Int, startedAt: Date, floor: Int) {
        self.halfLifeSeconds = halfLifeSeconds
        self.startedAt = startedAt
        self.floor = floor
    }

    /// Deterministic token fragment for the signing payload. The instant is
    /// rendered as fractional seconds since the reference date — the same
    /// locale/calendar/timezone-independent numeric form the grant uses for
    /// `issuedAt`, so the bytes are identical on every platform.
    var signingToken: String {
        "halfLife:\(halfLifeSeconds)|start:\(startedAt.timeIntervalSinceReferenceDate)|floor:\(floor)"
    }

    /// The effective content level of a `baseLevel` capability at `now`.
    ///
    /// Deterministic in `now`: `elapsed` is clamped to a non-negative value so a
    /// `now` before `startedAt` yields the undecayed `baseLevel`, and a
    /// non-positive `halfLifeSeconds` is clamped to 1 so the exponent is always
    /// finite. The surviving level is `baseLevel * 0.5^(elapsed/halfLife)`,
    /// with the factor from `SubstrateML.MatrixDecay.decayFactor` (the one
    /// half-life formula shared by every decaying surface), rounded to the
    /// nearest integer (`.toNearestOrAwayFromZero`), then floored at `floor`.
    ///
    /// The result is additionally capped at `baseLevel` so a persisted `floor`
    /// that exceeds the original grant level (e.g., a corrupt row or a tampered
    /// policy) cannot raise effective access above what was granted. Decay is
    /// strictly attenuating — `effectiveLevel` never returns more than `baseLevel`.
    func effectiveLevel(baseLevel: Int, now: Date) -> Int {
        let elapsed = max(0.0, now.timeIntervalSince(startedAt))
        let halfLife = Double(max(1, halfLifeSeconds))
        let surviving = Double(baseLevel)
            * MatrixDecay.decayFactor(elapsedSeconds: elapsed, halfLifeSeconds: halfLife)
        let rounded = Int(surviving.rounded(.toNearestOrAwayFromZero))
        // Cap at baseLevel: time-aging is strictly attenuating — floor must not
        // raise access above the original grant's content level even if the
        // persisted decay_floor column contains a value that exceeds contentLevel.
        return min(baseLevel, max(floor, rounded))
    }
}
