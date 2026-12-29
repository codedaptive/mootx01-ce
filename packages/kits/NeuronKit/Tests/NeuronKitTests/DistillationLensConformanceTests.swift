import Testing
import Foundation
@testable import NeuronKit
import SubstrateML
import struct ContextDistillLib.ReferenceExpansionLimits

// MARK: - Distillation Lens Conformance Tests
//
// Conformance gate: fixed DistillationInput (cluster_5) → assert LensResult
// fields match expected values.
//
// cluster_5: Alice+CERN appear in 4/5 memories (df=0.8 > τ_maj for M=5),
// M5 has no features. The capitalization-heuristic defaultExtractor produces
// succeeded=true and confidence >= 0.7 on this fixture.
//
// All tests pass `DistillationPipeline.defaultExtractor` EXPLICITLY to both
// `distillCluster` and `DistillationPipeline.run`. This decouples the lens
// pass-through contract from whatever the production default extractor is.
// The production default (NeuronKit.hmmFeatureExtractor) is tested separately
// in HMMFeatureExtractorTests.swift.
//
// Render limits: `distilledText` is produced only when the caller passes
// renderLimits. Every test passes explicitRenderLimits, except the skipped run
// in nilRenderLimitsSkipRenderingStructureUnchanged, which passes nil.

// Explicit render bounds. ReferenceExpansionLimits has no default value; this
// pair is MootProductIdentity's product default (reference_expansion_max_bytes
// 8_388_608, reference_expansion_max_ratio 64).
private let explicitRenderLimits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)

@Suite("DistillationLensConformance")
struct DistillationLensConformanceTests {

    // cluster_5 fixture: the fixed input for the conformance gate above.
    // Cluster ID is "test-cluster-dp2" to avoid collision with existing pipeline tests.
    private func cluster5() -> DistillationInput {
        DistillationInput(
            memoryContents: [
                "Research by Alice at CERN on particle physics",
                "The lab where Alice works is CERN facility",
                "Studies conducted by Alice show CERN advances science",
                "Data from CERN shows Alice leading breakthrough research",
                "Maintenance was completed on schedule today",
            ],
            clusterID: "test-cluster-dp2",
            sourceIDs: ["src-0", "src-1", "src-2", "src-3", "src-4"]
        )
    }

    // Complete rendering retains these distinct units in source order.
    // Uses defaultExtractor explicitly to decouple from the production default.
    @Test("cluster_5: distilledText renders byte-exact (§13.9)")
    func distilledTextRendering() {
        let result = NeuronKit.distillCluster(
            input: cluster5(), extractFeatures: DistillationPipeline.defaultExtractor,
            renderLimits: explicitRenderLimits)
        #expect(result.succeeded)
        #expect(result.distilledText
            == "Research by Alice at CERN on particle physics\n"
            + "The lab where Alice works is CERN facility\n"
            + "Studies conducted by Alice show CERN advances science\n"
            + "Data from CERN shows Alice leading breakthrough research\n"
            + "Maintenance was completed on schedule today")
    }

    // confidence is passed through from DistillationOutput unchanged.
    // Running the pipeline directly and through the lens must yield identical confidence.
    // Uses defaultExtractor and the same renderLimits explicitly on both sides to
    // isolate the lens projection contract.
    @Test("cluster_5: confidence equals pipeline output (pass-through)")
    func confidencePassThrough() {
        let input = cluster5()
        let pipelineOutput = DistillationPipeline.run(
            input: input, extractFeatures: DistillationPipeline.defaultExtractor,
            renderLimits: explicitRenderLimits)
        let lensResult = NeuronKit.distillCluster(
            input: input, extractFeatures: DistillationPipeline.defaultExtractor,
            renderLimits: explicitRenderLimits)
        #expect(lensResult.confidence == pipelineOutput.confidence)
    }

    // injectionDepth == .factoidOnly for cluster_5.
    // cluster_5 produces confidence >= 0.7 with defaultExtractor, placing it in
    // the factoidOnly range (conf >= 0.7) per InjectionDepth thresholds.
    // Uses defaultExtractor explicitly to decouple from the production default.
    @Test("cluster_5: injectionDepth is .factoidOnly (conf >= 0.7)")
    func injectionDepthFactoidOnly() {
        let result = NeuronKit.distillCluster(
            input: cluster5(), extractFeatures: DistillationPipeline.defaultExtractor,
            renderLimits: explicitRenderLimits)
        #expect(result.confidence >= 0.7)
        #expect(result.injectionDepth == .factoidOnly)
    }

    // nil renderLimits skip rendering: distilledText is empty. Every structural
    // field matches the explicit-limits run on the same successful fixture, so
    // the render limits decide the text output and nothing else.
    // Uses defaultExtractor explicitly to decouple from the production default.
    @Test("cluster_5: nil renderLimits skip rendering; structure matches explicit run")
    func nilRenderLimitsSkipRenderingStructureUnchanged() {
        let input = cluster5()
        let skipped = NeuronKit.distillCluster(
            input: input, extractFeatures: DistillationPipeline.defaultExtractor,
            renderLimits: nil)
        let rendered = NeuronKit.distillCluster(
            input: input, extractFeatures: DistillationPipeline.defaultExtractor,
            renderLimits: explicitRenderLimits)
        #expect(rendered.succeeded)
        #expect(skipped.distilledText.isEmpty)
        #expect(!rendered.distilledText.isEmpty)
        #expect(skipped.succeeded == rendered.succeeded)
        #expect(skipped.confidence == rendered.confidence)
        #expect(skipped.uncertain == rendered.uncertain)
        #expect(skipped.snr == rendered.snr)
        #expect(skipped.deltaType == rendered.deltaType)
        #expect(skipped.failureReason == rendered.failureReason)
        #expect(skipped.injectionDepth == rendered.injectionDepth)
    }
}
