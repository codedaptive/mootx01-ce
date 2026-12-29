import Foundation
import GeniusLocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

/// Moment — temporal fingerprint signature recipe (Lens 1, Time).
///
/// Reads the primary window's fingerprints from the estate, derives each
/// comparison window's OR-reduced summary the same way, and surfaces the
/// MomentSignature lens to rank how closely the comparison windows resemble
/// the primary. "What does this moment look like, and which other moments
/// feel most like it?"
///
/// Layer discipline (SPEC § 7 B-1/B-2): pure sequencing over a GLK dormant
/// read (`glkFingerprintsCaptured`) and NeuronKit `momentSignature`. Read-only
/// (B-6, I-6). No write verb. `now` is passed in, so the result is deterministic.
public enum Moment {

    /// Read the primary window's fingerprints, OR-reduce each comparison
    /// window to a single candidate, and surface the MomentSignature lens.
    ///
    /// An empty primary window or empty candidate list yields a zero
    /// signature and empty ranking (B-8 total-over-edge-input posture).
    ///
    /// - Parameters:
    ///   - kit: Open GeniusLocusKit instance.
    ///   - handle: Open estate handle.
    ///   - window: Primary date range; the OR-reduced signature characterises
    ///     this moment.
    ///   - comparisonWindows: Date ranges to rank against the primary signature.
    ///     Windows with no fingerprints contribute no candidate (skipped).
    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        window: ClosedRange<Date>,
        comparisonWindows: [ClosedRange<Date>],
        now: Date
    ) async throws -> MomentOutput {
        try await run(reads: kit, handle: handle, window: window, comparisonWindows: comparisonWindows, now: now)
    }

    static func run(
        reads: some RecipeEstateReads,
        handle: EstateHandle,
        window: ClosedRange<Date>,
        comparisonWindows: [ClosedRange<Date>],
        now: Date
    ) async throws -> MomentOutput {
        let primaryFPs = try await reads.glkFingerprintsCaptured(in: handle, window: window, now: now)
        let windowCount = primaryFPs.count

        let primaryRows: [RowLite] = primaryFPs.map {
            RowLite(fingerprint: $0, captureHLC: .zero)
        }

        var comparisonCounts: [Int] = []
        var candidates: [Fingerprint256] = []
        for cw in comparisonWindows {
            let fps = try await reads.glkFingerprintsCaptured(in: handle, window: cw, now: now)
            comparisonCounts.append(fps.count)
            if !fps.isEmpty {
                candidates.append(MomentSummary.orReduce(fps))
            }
        }

        let result = NeuronKit.momentSignature(
            fingerprints: primaryRows,
            candidates: candidates)

        return MomentOutput(
            result: result,
            windowCount: windowCount,
            comparisonCounts: comparisonCounts)
    }
}
