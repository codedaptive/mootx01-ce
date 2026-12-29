import AriaMCPWire
import Foundation
import GeniusLocusKit
import NeuronKit

extension AriaV2Dream {
    /// Source-faithful adapter over the live GeniusLocus/NeuronKit seams used
    /// by the existing dream cycle.  It performs the matrix rebuild and then
    /// returns the actual `DreamingCycleReport` receipt from the lower engine.
    public struct GeniusLocusLower: Lower {
        public let kit: GeniusLocusKit

        /// Full-estate association probe ceiling used when `associates="all"`.
        /// The named constant prevents the nil path (unbounded probing) while
        /// keeping the limit explicit and auditable.  Internal, not public:
        /// the tests reach it through `@testable import AriaMCP`, so the pin
        /// costs no public surface.  Kept equal to the Rust
        /// `DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE_PUB` (recipe_tools/dream_associate_all_mode_max_probe_pub.rs) so both
        /// ports probe the same ceiling.
        static let allModeMaxProbe: Int = 10_000

        public init(kit: GeniusLocusKit) {
            self.kit = kit
        }

        public func run(
            _ admission: Admission,
            request: Request
        ) async -> Result<SourceOutcome, Failure> {
            guard request.estateID == nil || request.estateID == admission.estateID else {
                return .failure(.refusal(.init(
                    code: "estate_unavailable",
                    message: "The requested estate is not available to this caller.",
                    retryable: false)))
            }

            do {
                try await kit.rebuildDerivedAccelerators(for: admission.handle, now: admission.now)
                let daemon = NeuronKit.dreamingDaemon(
                    reader: EstateDreamingReader(handle: admission.handle, kit: kit),
                    sink: EstateDreamingSink(handle: admission.handle, kit: kit),
                    policyStore: InMemoryDreamingPolicyStore())
                let report = try await daemon.triggerDreamingCycle(
                    now: admission.now, sessionID: admission.sessionID)
                let hunt = try await kit.huntContradictions(
                    in: admission.handle, probeLimit: 500, now: admission.now)

                // Resolve association sweep probe limit from the `associates` mode:
                //   "all"    → full-estate pass, bounded by allModeMaxProbe (10_000)
                //   "off"    → skip the sweep entirely; associations fields are absent
                //   "recent" → same path as nil (defaultProbeLimit, 50 probes); named default
                //   nil      → same path as "recent"; absent value takes the default cadence
                // "recent" and nil are deliberately identical: the decoder admits "recent" and
                // stores it as "recent", but the runner's else-branch applies in both cases
                // because neither is "off" and neither is "all". Test
                // dreamAssociatesAbsentAndRecentAreIdentical in
                // DreamAssociatesDispatchTests+AbsentAndRecent.swift proves this through a
                // single-estate three-pass design: a first pass with associates absent
                // settles the estate, a second pass with "recent" probes the same
                // default window and adds zero new associations, a third pass with
                // "all" reaches past the default window and adds more. A probe-limit
                // divergence between the absent path and "recent" would cause the
                // second pass to reach drawers the first never probed, add more than
                // zero, and fail the gate.
                let associatesMode = request.associates?.lowercased()
                let associationsWritten: Int?
                let associationsNonUniqueProbes: Int?
                if associatesMode == "off" {
                    associationsWritten = nil
                    associationsNonUniqueProbes = nil
                } else {
                    let probeLimit = associatesMode == "all"
                        ? Self.allModeMaxProbe
                        : VectorSimilaritySignal.defaultProbeLimit
                    let sweep = try await kit.associateSweep(
                        in: admission.handle,
                        probeLimit: probeLimit,
                        now: admission.now)
                    associationsWritten = sweep.written
                    associationsNonUniqueProbes = sweep.nonUniqueProbes
                }

                let subjectsBackfilled: Int?
                if await kit.subjectProducerPipeline(for: admission.handle) != nil {
                    if try await kit.countSubjectDebt(in: admission.handle) > 0 {
                        subjectsBackfilled = try await kit.subjectBackfillSweep(
                            admission.handle, batchLimit: 32, now: admission.now).written
                    } else {
                        subjectsBackfilled = nil
                    }
                } else {
                    subjectsBackfilled = nil
                }
                return .success(.completed(.receipt(
                    from: report,
                    contradictionsProposed: hunt.proposed.count,
                    contradictionCandidatesBorderline: hunt.borderline.count,
                    subjectsBackfilled: subjectsBackfilled,
                    associationsWritten: associationsWritten,
                    associationsNonUniqueProbes: associationsNonUniqueProbes)))
            } catch {
                return .failure(.refusal(.init(
                    code: "dream_unavailable",
                    message: "The selected estate could not complete its dreaming cycle.",
                    retryable: true)))
            }
        }
    }
}
