import AriaMCPWire
import Foundation
import EideticLib
import GeniusLocusKit
import LatticeLib
import LocusKit
import PersistenceKit
import VaultKit

/// The FDC reclassification helpers: the sentinel code and floor meta key,
/// anchor normalization, the repair rule, and the parallel classify pass.
extension AriaV2GeniusLocusDataMobilityAuthority {
    /// The `000` sentinel code that the FDC classifier emits when content
    /// cannot be mapped to a subject category. Mirrors ToolDispatcher's
    /// `defaultLatticeAnchor.udcCode`.
    static let fdcSentinelCode = "000"

    /// Estate-wide floor meta key: after a successful full-mode no-limit apply
    /// with no non-candidate changes, this records the composite
    /// classifier/artifact version against which all active stored anchors have
    /// been checked or repaired. Also read by `moot_estate_status` to report
    /// `fdc_recalculation` state.
    static let fdcRecalcedDataVersionMetaKey = "aria.fdc.recalced_data_version"

    static func normalizedFDCCode(_ code: String) -> String {
        let trimmed = code.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? fdcSentinelCode : trimmed
    }

    static func normalizedQID(_ qid: String?) -> String? {
        guard let qid else { return nil }
        let trimmed = qid.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? nil : trimmed
    }

    static func shouldRepairFDCAnchor(
        mode: FDCReclassifyMode,
        oldCode: String,
        oldQID: String?,
        newCode: String,
        newQID: String?
    ) -> Bool {
        switch mode {
        case .all:
            return true
        case .suspectOnly:
            return newCode == fdcSentinelCode
                || oldCode == fdcSentinelCode
                || (oldCode == newCode && oldQID != newQID)
        }
    }

    /// Classify each content/kind pair to its FDC anchor across a bounded
    /// worker pool, returning anchors in the SAME order as `inputs`.
    ///
    /// `EideticLib.lookup(_:contentKind:)` never records novel tokens (EideticLib
    /// SPEC B-7), so it skips the shared novel-token cache write. The remaining
    /// artifacts on its path (reference tables, ranker, Q-ID-closure memo) are
    /// read-only after init or lock-guarded. The lookup is therefore a pure
    /// function of its arguments over the pinned artifacts and is safe to call
    /// concurrently, so classifying in parallel yields the exact anchor each
    /// content would produce serially, regardless of scheduling. Concurrency is
    /// bounded to the active core count via a sliding TaskGroup window so a
    /// large estate does not spawn one task per drawer. Order is preserved by
    /// scattering results into an index-keyed buffer, so the serial
    /// audited-write phase sees scan order.
    static func classifyContentsInParallel(
        _ inputs: [FDCReclassifyInput]
    ) async -> [Anchor] {
        let count = inputs.count
        if count == 0 { return [] }
        let maxConcurrency = max(1, ProcessInfo.processInfo.activeProcessorCount)

        var results = [Anchor?](repeating: nil, count: count)
        await withTaskGroup(of: (Int, Anchor).self) { group in
            var next = 0
            let window = min(maxConcurrency, count)
            while next < window {
                let i = next
                let input = inputs[i]
                group.addTask {
                    (i, EideticLib.lookup(
                        input.content, contentKind: input.contentKind))
                }
                next += 1
            }
            while let (i, anchor) = await group.next() {
                results[i] = anchor
                if next < count {
                    let j = next
                    let input = inputs[j]
                    group.addTask {
                        (j, EideticLib.lookup(
                            input.content, contentKind: input.contentKind))
                    }
                    next += 1
                }
            }
        }
        return results.map { $0! }
    }
}
