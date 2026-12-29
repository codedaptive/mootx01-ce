import Foundation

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

/// Source of the K-of-N `(xᵢ, yᵢ)` shares custody mode 3 reconstructs the
/// scope key from, plus the count still valid at a given instant.
///
/// Appendix B.3 specifies the xi pool as "cryptographically random
/// estate-internal data that evolves at a predictable rate." The
/// substrate has no such live feed wired to the grant surface, so this
/// protocol is the injection seam: a conformance-testable reference
/// provider ships here; a production provider backed by real
/// estate-internal data is not yet implemented.
protocol DecayShareProvider: Sendable {
    /// N — the total number of shares the polynomial was split into.
    var totalShares: Int { get }

    /// All N share points. Drift consumes them from the tail: the first
    /// `validShareCount(now:)` points are the ones still recoverable.
    func sharePoints() -> [DecaySharePoint]

    /// How many of the N shares remain valid (uncorrupted) at `now`.
    func validShareCount(now: Date) -> Int
}
