import SynapseKit
import Testing

@testable import CorpusKit

@Suite struct CorpusDesiredClaimsTests {
    /// SPEC I-21; Rust twin: desired_claim_keys_released_slot_gets_lane_zero_only.
    @Test func releasedSlotGetsLaneZeroOnly() async {
        let desired = await CorpusContentEngine.desiredClaims(
            slots: [("corpus-deterministic-v1", "1.0.0")],
            attached: false,
            existing: [VectorRepresentationKey(
                modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 0)],
            hasCoverageRow: { _ in true })

        let expected: Set<VectorRepresentationKey> = [
            VectorRepresentationKey(modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 0),
        ]
        #expect(desired == expected)
    }

    /// SPEC I-21; Rust twin: desired_claim_keys_held_lane_one_is_kept_without_a_probe.
    @Test func heldLaneOneIsKeptWithoutAProbe() async {
        var probed: [String] = []
        let desired = await CorpusContentEngine.desiredClaims(
            slots: [("corpus-deterministic-v1", "1.0.0")],
            attached: false,
            existing: [
                VectorRepresentationKey(modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 0),
                VectorRepresentationKey(modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 1),
            ],
            hasCoverageRow: { modelID in
                probed.append(modelID)
                return true
            })

        let expected: Set<VectorRepresentationKey> = [
            VectorRepresentationKey(modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 0),
            VectorRepresentationKey(modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 1),
        ]
        #expect(desired == expected)
        #expect(probed.isEmpty)
    }

    /// SPEC I-21; Rust twin: desired_claim_keys_provider_new_to_a_released_estate_gets_lane_one.
    @Test func providerNewToAReleasedEstateGetsLaneOne() async {
        let desired = await CorpusContentEngine.desiredClaims(
            slots: [("corpus-deterministic-v1", "1.0.0"), ("random-indexing-v1", "1.1.0")],
            attached: false,
            existing: [VectorRepresentationKey(
                modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 0)],
            hasCoverageRow: { modelID in modelID == "corpus-deterministic-v1" })

        let expected: Set<VectorRepresentationKey> = [
            VectorRepresentationKey(modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 0),
            VectorRepresentationKey(modelID: "random-indexing-v1", modelVersion: "1.1.0", vectorIndex: 0),
            VectorRepresentationKey(modelID: "random-indexing-v1", modelVersion: "1.1.0", vectorIndex: 1),
        ]
        #expect(desired == expected)
    }

    /// SPEC I-21; Rust twin: desired_claim_keys_attached_mode_claims_lane_zero_for_the_default_slot_only.
    @Test func attachedModeClaimsLaneZeroForTheDefaultSlotOnly() async {
        let desired = await CorpusContentEngine.desiredClaims(
            slots: [("a", "1"), ("b", "1")],
            attached: true,
            existing: [],
            hasCoverageRow: { _ in false })

        let expected: Set<VectorRepresentationKey> = [
            VectorRepresentationKey(modelID: "a", modelVersion: "1", vectorIndex: 0),
            VectorRepresentationKey(modelID: "a", modelVersion: "1", vectorIndex: 1),
            VectorRepresentationKey(modelID: "b", modelVersion: "1", vectorIndex: 1),
        ]
        #expect(desired == expected)
    }

    /// SPEC I-21; Rust twin: desired_claim_keys_fresh_estate_claims_both_lanes.
    @Test func freshEstateClaimsBothLanes() async {
        let desired = await CorpusContentEngine.desiredClaims(
            slots: [("corpus-deterministic-v1", "1.0.0")],
            attached: false,
            existing: [],
            hasCoverageRow: { _ in false })

        let expected: Set<VectorRepresentationKey> = [
            VectorRepresentationKey(modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 0),
            VectorRepresentationKey(modelID: "corpus-deterministic-v1", modelVersion: "1.0.0", vectorIndex: 1),
        ]
        #expect(desired == expected)
    }

    private enum ProbeError: Error {
        case failed
    }

    /// SPEC I-21; Rust twin: desired_claim_keys_probe_error_propagates.
    @Test func probeErrorPropagates() async {
        await #expect(throws: ProbeError.failed) {
            try await CorpusContentEngine.desiredClaims(
                slots: [("corpus-deterministic-v1", "1.0.0")],
                attached: false,
                existing: [],
                hasCoverageRow: { _ in throw ProbeError.failed })
        }
    }
}
