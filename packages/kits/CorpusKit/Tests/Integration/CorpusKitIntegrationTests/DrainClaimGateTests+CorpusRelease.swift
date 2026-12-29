import CorpusKitTestSupport
import Foundation
import QueueKit
import Testing
@testable import CorpusKit

extension DrainClaimGateTests {
    @Test(.scratchDirectory)
    func aClosedCorpusTakesNeitherLease() async throws {
        let storage = try makeScratchStorage()
        let sibling = try storage.configuration.queueSibling(filename: "queue.sqlite")
        let queueURL = try #require(sibling.backend.sqliteURLForShards)
        let directory = queueURL.deletingLastPathComponent()
        let encodeProbe = DrainLease(directory: directory, stream: "encode", instanceToken: "probe")
        let importProbe = DrainLease(directory: directory, stream: "import", instanceToken: "probe")
        let gate = DrainClaimGateStandIn(sampler: {
            let encodeHeld = encodeProbe.isHeldByOther(now: Date())
            let importHeld = importProbe.isHeldByOther(now: Date())
            return encodeHeld || importHeld
        })
        let corpus = try await Corpus(storage: storage, models: [.deterministic], claimGate: gate)
        do {
            try await corpus.mountIngestQueue()
            _ = try #require(await gate.waitForAsks(atLeast: 6))
            let samples = await gate.samples
            #expect(samples.count >= 6)
            #expect(!samples.contains(true))
        } catch {
            await corpus.dropIngestQueue()
            throw error
        }
        await corpus.dropIngestQueue()
    }

    @Test(.scratchDirectory)
    func aCorpusHolderReleasesBothLeasesWhenItsGateCloses() async throws {
        let storage = try makeScratchStorage()
        let gate = DrainClaimGateStandIn(open: true)
        let corpus = try await Corpus(storage: storage, models: [.deterministic], claimGate: gate)
        let sibling = try storage.configuration.queueSibling(filename: "queue.sqlite")
        let queueURL = try #require(sibling.backend.sqliteURLForShards)
        let directory = queueURL.deletingLastPathComponent()
        let encodeProbe = DrainLease(directory: directory, stream: "encode", instanceToken: "probe")
        let importProbe = DrainLease(directory: directory, stream: "import", instanceToken: "probe")
        do {
            try await corpus.mountIngestQueue()
            var asks = 0
            var encodeHeld = false
            var importHeld = false
            for _ in 0..<100 {
                asks = try #require(await gate.waitForAsks(atLeast: asks + 1))
                encodeHeld = encodeProbe.isHeldByOther(now: Date())
                importHeld = importProbe.isHeldByOther(now: Date())
                if encodeHeld && importHeld { break }
            }
            try #require(encodeHeld && importHeld)
            _ = await gate.close()
            let deadline = ContinuousClock.now.advanced(by: .seconds(5))
            while (encodeProbe.isHeldByOther(now: Date()) || importProbe.isHeldByOther(now: Date()))
                    && ContinuousClock.now < deadline {
                try await Task.sleep(for: .milliseconds(10))
            }
            #expect(!encodeProbe.isHeldByOther(now: Date()))
            #expect(!importProbe.isHeldByOther(now: Date()))
        } catch {
            await corpus.dropIngestQueue()
            throw error
        }
        await corpus.dropIngestQueue()
    }
}
