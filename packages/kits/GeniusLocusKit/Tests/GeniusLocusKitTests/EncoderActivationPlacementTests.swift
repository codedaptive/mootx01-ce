// EncoderActivationPlacementTests.swift
// The compute unit the encoders report; design notes in
// EncoderActivationTests.swift.

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitProviders
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// A recorded-row encoder loaded on the GPU fallback that counts the duty's
/// engine re-attempts.
private final class FallbackPlacedEncoder: SpanEncoder, @unchecked Sendable {
    let spec = EncoderModelSpec(row: GeniusLocusKit.defaultEncoderModelRow(isActive: true))
    private let lock = NSLock()
    private var count = 0
    var reattempts: Int { lock.withLock { count } }
    private func vector() -> [Float] {
        var v = [Float](repeating: 0, count: spec.dim)
        v[0] = 1
        return v
    }
    func encodeQuery(_ text: String) async throws -> [Float] { vector() }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map { _ in vector() } }
    func computePlacement() async -> ComputePlacement? {
        .fallback(.gpu, reason: "no ANE resources (transient; retry)")
    }
    func reattemptEngine() async { lock.withLock { count += 1 } }
}

/// A pair scorer with no compute-unit choice and no model: it is never asked
/// to score, only to be reported.
private struct UnitlessPairScorer: PairScorer {
    let profile = CrossEncoderProfile.minilmL6
    let backend = "test-double"
    func score(query: String, spans: [String]) async throws -> [Float] { spans.map { _ in 0 } }
}

@Suite("Encoder activation — the reported compute unit", .serialized, .scratchDirectory)
struct EncoderActivationPlacementTests {

    private static let now = Date(timeIntervalSince1970: 1_790_000_000)

    @Test("the span-encode and fact-vector lanes name the encoder's unit, and the duty re-attempts the engine")
    func placementInTheStatusAndTheDuty() async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SpyResolver())
        let url = scratchURL(prefix: "glk-encoder-act")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "encoder-placement"),
                                             params: glkParams(estateName: "EncoderPlacementEstate"), now: Self.now)
        let encoder = FallbackPlacedEncoder()
        await kit.registerSpanEncoder(encoder, for: handle)
        _ = try await kit.capture(handle, CaptureFrame(
            content: "encoder placement drawer content", channel: .typed, room: "encoder-placement",
            latticeAnchor: .udc("000"), addedBy: "encoder-placement", embeddingModelID: "test-v1"), now: Self.now)
        _ = try await kit.runSpanEncodeBatch(handle: handle, now: Self.now)
        #expect(encoder.reattempts >= 1, "the span-encode duty re-attempts the engine before it encodes")

        let expected = "model: \(EncoderModelSeed.modelID) on gpu (fallback: no ANE resources (transient; retry))"
        let statuses = try await kit.drainStatuses(handle, now: Self.now)
        #expect(statuses.first { $0.name == DrainStatus.spanEncodeName }?.detail == expected)
        #expect(statuses.first { $0.name == DrainStatus.factVectorsName }?.detail == expected)
        try await kit.close(handle)
    }

    @Test("a placement on each rung of the ladder reports its own unit and reason")
    func reportPerRung() {
        let model = EncoderModelSeed.modelID
        #expect(EncoderPlacementReport(kind: .span, lane: .recall, modelID: model, requestedUnit: .neuralEngine,
                                       placement: .neuralEngine)
            == EncoderPlacementReport(kind: .span, lane: .recall, modelID: model, requestedUnit: .neuralEngine,
                                      unit: .neuralEngine))
        #expect(EncoderPlacementReport(kind: .span, lane: .recall, modelID: model, requestedUnit: .neuralEngine,
                                       placement: .fallback(.gpu, reason: "busy"))
            == EncoderPlacementReport(kind: .span, lane: .recall, modelID: model, requestedUnit: .neuralEngine,
                                      unit: .gpu, fallbackReason: "busy"))
        #expect(EncoderPlacementReport(kind: .span, lane: .recall, modelID: model, requestedUnit: .neuralEngine,
                                       placement: .fallback(.cpu, reason: "busy"))
            == EncoderPlacementReport(kind: .span, lane: .recall, modelID: model, requestedUnit: .neuralEngine,
                                      unit: .cpu, fallbackReason: "busy"))
    }

    @Test("encoderPlacements reports the span encoder's unit and the cross encoder's slot, and the serve line prints them")
    func placementsRead() async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SpyResolver())
        let url = scratchURL(prefix: "glk-encoder-act")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "encoder-placement-read"),
                                             params: glkParams(estateName: "EncoderPlacementReadEstate"), now: Self.now)
        let packaged = CrossEncoderProfile.minilmL6.modelID
        // No model directory resolves, so no span encoder loads. A build that
        // can load the cross encoder tried at activation and recorded the
        // failure, so it reads not-loaded with the stage's reason; a build
        // without the trait has no cross entry.
#if MOOTX01_CROSS_ENCODER
        let failed = EncoderPlacementReport(
            kind: .cross, lane: .recall, modelID: packaged, requestedUnit: .neuralEngine, unit: .notLoaded,
            fallbackReason: CrossEncoderStage.Reason.modelUnavailable)
        let failedBulk = EncoderPlacementReport(
            kind: .cross, lane: .bulk, modelID: packaged, requestedUnit: .neuralEngine, unit: .notLoaded,
            fallbackReason: CrossEncoderStage.Reason.modelUnavailable)
        #expect(await kit.encoderPlacements(for: handle) == [failed, failedBulk])
#else
        #expect(await kit.encoderPlacements(for: handle).isEmpty)
#endif

        await kit.registerSpanEncoder(FallbackPlacedEncoder(), for: handle)
        await kit.registerPairScorer(UnitlessPairScorer(), for: handle)
        // Both lanes on the engine by default: the bulk lane shares each encoder and reports its placement.
        let span = EncoderPlacementReport(kind: .span, lane: .recall, modelID: EncoderModelSeed.modelID,
                                          requestedUnit: .neuralEngine, unit: .gpu,
                                          fallbackReason: "no ANE resources (transient; retry)")
        let spanBulk = EncoderPlacementReport(kind: .span, lane: .bulk, modelID: EncoderModelSeed.modelID,
                                              requestedUnit: .neuralEngine, unit: .gpu,
                                              fallbackReason: "no ANE resources (transient; retry)")
        let cross = EncoderPlacementReport(kind: .cross, lane: .recall, modelID: packaged,
                                           requestedUnit: .neuralEngine, unit: .cpu)
        let crossBulk = EncoderPlacementReport(kind: .cross, lane: .bulk, modelID: packaged,
                                               requestedUnit: .neuralEngine, unit: .cpu)
        #expect(await kit.encoderPlacements(for: handle) == [span, spanBulk, cross, crossBulk])

        let uuid = handle.estateUUID.uuidString.lowercased()
        #expect(span.serveLine(estateUUID: handle.estateUUID)
            == "mootx01 encoder: estate \(uuid) \(EncoderModelSeed.modelID) span recall on gpu (requested neural-engine) (fallback: no ANE resources (transient; retry))")
        #expect(cross.serveLine(estateUUID: handle.estateUUID)
            == "mootx01 encoder: estate \(uuid) \(packaged) cross recall on cpu (requested neural-engine)")
        #expect(crossBulk.serveLine(estateUUID: handle.estateUUID)
            == "mootx01 encoder: estate \(uuid) \(packaged) cross bulk on cpu (requested neural-engine)")
        try await kit.close(handle)
    }
}
