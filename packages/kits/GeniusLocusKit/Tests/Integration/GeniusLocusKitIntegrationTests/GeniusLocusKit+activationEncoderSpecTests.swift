import Testing
import CorpusKit
import LocusKit
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

private enum RegistryFailure: Error { case unreadable }

private extension GeniusLocusKit {
    func stubActiveEncoder(_ read: @escaping @Sendable (EstateHandle) async throws -> EncoderModelRow?) {
        testActiveEncoderModelRecord = read
    }
}

@Suite struct ActivationEncoderSpecTests {
    @Test func activeRowBecomesSpec() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.stubActiveEncoder { _ in
            EncoderModelRow(modelID: "model-w80", modelVersion: "v2", dim: 384,
                            queryPrefix: "query: ", docPrefix: "doc: ", pooling: .cls,
                            tokenizerHash: "hash", windowWords: 80, overlapDivisor: 4,
                            maxSpans: 12, maxSequence: 512, isActive: true)
        }
        let spec = try #require(await kit.activationEncoderSpec(for: handle))
        #expect(spec.modelID == "model-w80")
        #expect(spec.modelVersion == "v2")
        #expect(spec.dim == 384)
        #expect(spec.queryPrefix == "query: ")
        #expect(spec.docPrefix == "doc: ")
        #expect(spec.pooling == EncoderModelSpec.Pooling.cls)
        #expect(spec.tokenizerHash == "hash")
        #expect(spec.windowWords == 80)
        #expect(spec.overlapDivisor == 4)
        #expect(spec.maxSpans == 12)
        #expect(spec.maxSequence == 512)
        #expect(await kit.encoderLaneOffLogged.contains(handle) == false)
    }

    @Test func missingRowReturnsNilAndRecordsLaneOff() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.stubActiveEncoder { _ in nil }
        #expect(await kit.activationEncoderSpec(for: handle) == nil)
        #expect(await kit.encoderLaneOffLogged.contains(handle))
    }

    @Test func closedEstateReturnsNilWithoutRecordingLaneOff() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.stubActiveEncoder { handle in
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        #expect(await kit.activationEncoderSpec(for: handle) == nil)
        #expect(await kit.encoderLaneOffLogged.contains(handle) == false)
    }

    @Test func unreadableRowReturnsNilAndRecordsLaneOff() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.stubActiveEncoder { _ in throw RegistryFailure.unreadable }
        #expect(await kit.activationEncoderSpec(for: handle) == nil)
        #expect(await kit.encoderLaneOffLogged.contains(handle))
    }
}
