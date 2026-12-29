import Foundation
import SubstrateKernel

// MARK: - Clean-room provenance (load-bearing legal text — do not edit)
//
// Custody mode 3 is implemented clean-room from the algorithmic
// description in Darwish and Zarras, "Digital Forgetting Using Key
// Decay," ACM SAC 2023, DOI: 10.1145/3555776.3577641, licensed CC BY
// 4.0. No code from the authors' Python prototype is used or
// referenced. The implementation derives from the published algorithmic
// description only. The activating party's
// `experimentalIPClearanceConfirmed: true` assertion is recorded in the
// grant audit record and is their legal responsibility, not the
// substrate's. See federation disclosure controls
// Appendix B.3 and B.8.

/// A deterministic, seeded reference `DecayShareProvider` for conformance
/// testing — NOT the production estate-internal data feed.
///
/// The polynomial's secret (constant term) and coefficients are derived
/// by SHA-256 from the injected `seed`, so a given `(seed, threshold,
/// totalShares)` always yields the identical secret — the property that
/// lets the issue path reconstruct the same scope key on demand. The
/// `seed` at the call site is bound to the estate identity key and the
/// grant id, so a mode-3 key is unique per grant.
///
/// This reference provider models drift on a fixed schedule keyed off `now`
/// and the grant's `DriftRate`, so the threshold-crossing behavior is
/// testable without a live feed. Wiring a real "evolving estate-internal
/// data" pool (Appendix B.3) is not part of this type.
///
/// This struct is the code that runs for mode-3 grants on confirmed IP
/// clearance: `ScopeKeyVault.issue` builds it on the live issue path. It is
/// "reference" because its shares are seeded deterministically rather than
/// drawn from an evolving estate-internal feed, not because it is test-only.
struct ReferenceDecayShareProvider: DecayShareProvider {

    let totalShares: Int
    /// K — the minimum number of valid shares needed to reconstruct.
    let threshold: Int
    let driftRate: DriftRate
    /// The instant the shares were minted (the grant's `issuedAt`); drift
    /// is measured forward from here.
    let createdAt: Date
    /// The reconstruction target: the polynomial evaluated at x = 0.
    /// Internal so conformance tests can assert the round-trip recovers it.
    let secret: DecayFieldElement

    private let points: [DecaySharePoint]

    /// Build the reference shares for `(threshold, totalShares, driftRate)`
    /// from `seed`. The degree-(K−1) polynomial has the seeded secret as
    /// its constant term; share i (for i in 1…N) is the polynomial
    /// evaluated at xᵢ = i.
    init(threshold: Int, totalShares: Int, driftRate: DriftRate, createdAt: Date, seed: Data) {
        self.threshold = threshold
        self.totalShares = totalShares
        self.driftRate = driftRate
        self.createdAt = createdAt

        // Coefficients c₀…c_{K-1}; c₀ is the secret. Each is a distinct
        // SHA-256 derivation off the seed so the polynomial is fixed by
        // the seed alone (deterministic reconstruction).
        var coefficients: [DecayFieldElement] = []
        for index in 0..<Swift.max(threshold, 1) {
            // Coefficient derivation uses SubstrateKernel.SHA256 (FIPS 180-4).
            let material = [UInt8](seed) + [UInt8]("decay-coef-\(index)".utf8)
            let digest = SHA256.hash(material)
            coefficients.append(DecayFieldElement(reducingBigEndian: Data(digest)))
        }
        self.secret = coefficients[0]

        // Evaluate the polynomial at xᵢ = i (i = 1…N) by Horner's method.
        var built: [DecaySharePoint] = []
        for shareIndex in 1...totalShares {
            let x = DecayFieldElement(UInt64(shareIndex))
            var y = coefficients[coefficients.count - 1]
            for coefIndex in stride(from: coefficients.count - 2, through: 0, by: -1) {
                y = y.multiplying(x).adding(coefficients[coefIndex])
            }
            built.append(DecaySharePoint(x: x, y: y))
        }
        self.points = built
    }

    func sharePoints() -> [DecaySharePoint] { points }

    /// Shares lost per day, keyed off the grant's drift rate. These rates
    /// are reference values for conformance, not a tuned production decay
    /// curve (Appendix B.3 calls the real window probabilistic).
    private var sharesLostPerDay: Double {
        switch driftRate {
        case .slow:     return 1
        case .moderate: return 5
        case .fast:     return 25
        }
    }

    func validShareCount(now: Date) -> Int {
        let elapsed = now.timeIntervalSince(createdAt)
        guard elapsed > 0 else { return totalShares }
        let lost = Int((elapsed / 86_400) * sharesLostPerDay)
        return Swift.max(0, totalShares - lost)
    }
}
