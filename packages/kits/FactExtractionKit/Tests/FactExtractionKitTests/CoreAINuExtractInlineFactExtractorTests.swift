#if os(macOS) && canImport(CoreAI)
@testable import FactExtractionKitProviders
import FactExtractionKit
import Foundation
import ModelRuntimeKit
import Synchronization
import Testing

struct CoreAINuExtractInlineFactExtractorTests {
    @Test("runtime takes its claim before loading and releases it when the load fails",
          arguments: [true, false])
    func runtimeTakesItsClaimBeforeLoading(claimHeld: Bool) async throws {
        let root = try tinyRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let configuration = try CoreAINuExtractWorkerConfiguration(assetURL: root.appendingPathComponent("tiny.aimodel"),
            tokenizerURL: root.appendingPathComponent("missing-tokenizer.json"), modelVersion: "r1", prefillTokens: 64)
        let claim = CoreAITinyLoadClaim()
        if claimHeld { try claim.claim() }
        let extractor = CoreAINuExtractInlineFactExtractor(configuration: configuration, aroundLoad: nil,
                                                           placements: ModelPlacements(), claim: claim)
        do {
            _ = try await extractor.runtime()
            Issue.record("a load over a missing tokenizer must not succeed")
        } catch {
            #expect((error as? RuntimeFailure == .resourceDenied) == claimHeld)
        }
        if !claimHeld {
            #expect(throws: Never.self) { try claim.claim() }
            claim.release()
        }
    }

    @Test("concurrent first runtime calls share one load; a failed shared load lets a later call load again",
          arguments: [(failedLoads: 0, totalLoads: 1), (failedLoads: 1, totalLoads: 2)])
    func concurrentFirstCallsShareOneLoad(row: (failedLoads: Int, totalLoads: Int)) async throws {
        let root = try tinyRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let configuration = try CoreAINuExtractWorkerConfiguration(assetURL: root.appendingPathComponent("tiny.aimodel"),
            tokenizerURL: root.appendingPathComponent("tokenizer.json"), modelVersion: "r1", prefillTokens: 64)
        let claim = CoreAITinyLoadClaim()
        let loads = Mutex(0)
        let (gate, gateOpener) = AsyncStream.makeStream(of: Void.self)
        let failedLoads = row.failedLoads
        let extractor = CoreAINuExtractInlineFactExtractor(configuration: configuration, aroundLoad: nil,
            placements: ModelPlacements(), claim: claim) { configuration, _ in
                let call = loads.withLock { count in
                    count += 1
                    return count
                }
                if call == 1 {
                    for await _ in gate {}
                }
                if call <= failedLoads { throw FactExtractionError.unavailable("stand-in load failed") }
                return CoreAINuExtractRuntime(spec: configuration.spec) { _, _ in "" }
            }

        let first = Task { try await extractor.runtime() }
        let second = Task { try await extractor.runtime() }
        for _ in 0..<10_000 {
            if await extractor.joinedLoads == 1 { break }
            await Task.yield()
        }
        #expect(await extractor.joinedLoads == 1)
        gateOpener.finish()

        let firstResult = await first.result
        let secondResult = await second.result
        let runtime: CoreAINuExtractRuntime
        if row.failedLoads == 0 {
            runtime = try firstResult.get()
            #expect(try secondResult.get() === runtime)
        } else {
            #expect(throws: FactExtractionError.unavailable("stand-in load failed")) { try firstResult.get() }
            #expect(throws: FactExtractionError.unavailable("stand-in load failed")) { try secondResult.get() }
            #expect(throws: Never.self) { try claim.claim() }
            claim.release()
            runtime = try await extractor.runtime()
        }
        #expect(try await extractor.runtime() === runtime)
        #expect(loads.withLock { $0 } == row.totalLoads)
        #expect(await extractor.joinedLoads == 1)
        #expect(throws: RuntimeFailure.resourceDenied) { try claim.claim() }
    }
}
#endif
