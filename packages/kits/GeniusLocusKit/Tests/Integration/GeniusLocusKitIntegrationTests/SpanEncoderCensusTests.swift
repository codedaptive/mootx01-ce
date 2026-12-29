import CorpusKit
import GeniusLocusKitTestSupport
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import Testing
@testable import GeniusLocusKit

@Suite struct SpanEncoderCensusTests {
    /// A really open in-memory estate: the census writers mark only handles
    /// in the estate registry, so every case needs one.
    private func openEstate(_ kit: GeniusLocusKit) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "span-encoder-census-tests")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
        return try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: factOffNow)
    }

    @Test func spanEncoderRegistrationMarksSpanEncode() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        #expect(await kit.dutyCensusByHandle[handle]?.dirty.contains(.spanEncode) != true)

        await kit.registerSpanEncoder(ScriptedSpanEncoder(), for: handle)

        #expect(await kit.dutyCensusByHandle[handle]?.dirty.contains(.spanEncode) == true)
    }

    @Test func spanRerankRegistrationDoesNotMarkSpanEncode() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let encoder = SpanEncoderQuerySeam(encoder: ScriptedSpanEncoder())
        let reader = SynapseSpanVectorReader(store: try VectorStore.shared(for: storage))
        #expect(await kit.dutyCensusByHandle[handle]?.dirty.contains(.spanEncode) != true)

        await kit.registerSpanRerank(encoder, spanVectors: reader, for: handle)

        #expect(await kit.dutyCensusByHandle[handle]?.dirty.contains(.spanEncode) != true)
    }

    @Test func deadLaneEncoderRegistrationDoesNotMarkSpanEncode() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(kit)
        let generation = await kit.derivedRebuildGenerations[handle]
        await kit.turnSpanEncoderLaneOff(for: handle, openGeneration: generation, spec: .floor, cause: "dead")
        #expect(await kit.dutyCensusByHandle[handle]?.dirty.contains(.spanEncode) != true)

        await kit.registerSpanEncoder(ScriptedSpanEncoder(), for: handle)

        #expect(await kit.dutyCensusByHandle[handle]?.dirty.contains(.spanEncode) != true)
    }
}
