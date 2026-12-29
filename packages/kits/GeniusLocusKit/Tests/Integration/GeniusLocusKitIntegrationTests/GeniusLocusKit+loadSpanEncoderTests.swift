import Foundation
import Testing
import CorpusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite struct LoadSpanEncoderTests {
    @Test func fatalMakerTurnsLaneOffAndReturnsNil() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.installSpanEncoderMaker { _, _, _, _ in throw EncoderError.modelDead("x") }
        let result = await kit.loadSpanEncoder(for: handle, spec: .floor, unit: .cpu, step: "load", directory: URL(fileURLWithPath: "/test-model"), batch: 8, openGeneration: generation)
        #expect(result == nil)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == "load model dead (x)")
    }

    @Test func nonFatalMakerLeavesLaneLiveAndReturnsNil() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.installSpanEncoderMaker { _, _, _, _ in throw EncoderError.loadFailed("x") }
        let result = await kit.loadSpanEncoder(for: handle, spec: .floor, unit: .cpu, step: "load", directory: URL(fileURLWithPath: "/test-model"), batch: 8, openGeneration: generation)
        #expect(result == nil)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
    }

}
