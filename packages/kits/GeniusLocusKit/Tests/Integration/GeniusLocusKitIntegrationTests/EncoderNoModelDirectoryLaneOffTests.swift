import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import Testing
@testable import GeniusLocusKit

@Suite("Encoder lane off when the model directory is absent", .scratchDirectory)
struct EncoderNoModelDirectoryLaneOffTests {
    @Test("recall activation records the missing directory once per open")
    func recallActivationRecordsMissingDirectory() async throws {
        let kit = GeniusLocusKit()
        let spy = SpyResolver()
        await kit.setModelDirectoryResolver(spy)
        let url = scratchURL(prefix: "glk-encoder-no-directory-recall")
        let newDatabase = try newEstateDatabase(at: url)
        let storage = try sqliteStorageAt(url)
        let handle = try await kit.provision(newDatabase: newDatabase, storage: storage,
                                             owner: OwnerCredentials(ownerIdentifier: "no-directory-recall"),
                                             params: glkParams(estateName: "NoDirectoryRecall"), now: fixedReferenceTime)
        let row = try #require(try await EncoderModelStore(storage: storage).active())
        #expect(spy.requested.contains(row.modelID))
        #expect(await kit.encoderLaneOffLogged == [handle])
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        #expect(await kit.encoderLaneOffLogged == [handle])
        try await kit.close(handle)
        #expect(await kit.encoderLaneOffLogged.isEmpty)
    }

    @Test("bulk requests record the missing directory once per open")
    func bulkRequestRecordsMissingDirectory() async throws {
        let kit = GeniusLocusKit()
        let spy = SpyResolver()
        await kit.setModelDirectoryResolver(spy)
        let url = scratchURL(prefix: "glk-encoder-no-directory-bulk")
        let owner = OwnerCredentials(ownerIdentifier: "no-directory-bulk")
        let initial = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                              owner: owner, params: glkParams(estateName: "NoDirectoryBulk"),
                                              now: fixedReferenceTime)
        try await kit.close(initial)
        let storage = try sqliteStorageAt(url)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let row = try #require(try await EncoderModelStore(storage: storage).active())
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .neuralEngine, bulk: .gpu))
        await kit.registerSpanEncoder(ScriptedSpanEncoder(spec: EncoderModelSpec(row: row)), for: handle)
        try #require(await kit.registeredSpanEncoder(for: handle) != nil)
        try #require(await kit.encoderLaneOffLogged.isEmpty)
        let previousRequests = spy.requested.count
        #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime) == nil)
        #expect(await kit.encoderLaneOffLogged == [handle])
        #expect(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime) == nil)
        #expect(Array(spy.requested.dropFirst(previousRequests)) == [row.modelID, row.modelID])
        #expect(await kit.encoderLaneOffLogged == [handle])
        try await kit.close(handle)
        #expect(await kit.encoderLaneOffLogged.isEmpty)
    }
}
