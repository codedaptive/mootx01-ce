// EngineLoadPolicyTests fixtures shared by the split files of the suite declared in EngineLoadPolicyTests.swift.

import Foundation
import Testing
import CoreAI
import CorpusKit
import ModelRuntimeKit
import ModelRuntimeKitProviders
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension EngineLoadPolicyTests {
    /// A policy whose re-attempt does not wait. A load's engine retries wait
    /// in ModelRuntimeKit, which the policy cannot replace, so a load test with
    /// engine refusals passes `backoff: [.zero, .zero]`.
    func policy(backoff: [Duration] = [.milliseconds(500), .milliseconds(1500)]) -> EngineLoadPolicy {
        EngineLoadPolicy(
            tries: 3, backoff: backoff, reattemptInterval: .seconds(60),
            sleep: { _ in }, now: { ContinuousClock.now }, refusedInProcess: { false },
            noteRefusal: {}, cacheRoot: TestScratch.directory.appendingPathComponent("coreai-cache"))
    }

    func asset(hashed: Bool = false) throws -> URL {
        let url = TestScratch.directory.appendingPathComponent("encoder.aimodel")
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        if hashed { try Data((0..<32).map { UInt8($0) }).write(to: url.appendingPathComponent("main.hash")) }
        return url
    }

    func makeEntryDirectory(for url: URL, under cacheRoot: URL) throws {
        let name = try #require(try CoreAICompiledCache.entryName(hashFile: url.appendingPathComponent("main.hash")))
        try FileManager.default.createDirectory(
            at: cacheRoot.appendingPathComponent(CoreAICompiledCache.currentOSVersion)
                .appendingPathComponent(CoreAICompiledCache.cacheFolderName()).appendingPathComponent(name),
            withIntermediateDirectories: true)
    }

    /// Records the units the policy's attempts are asked to open.
    actor AttemptLog {
        var attempts: [ComputePlacement.Unit] = []
        func record(_ attempt: ComputePlacement.Unit) { attempts.append(attempt) }
    }

    /// Counts the refusal notes a policy makes.
    final class NoteCount: @unchecked Sendable {
        private let lock = NSLock()
        private var count = 0
        var value: Int { lock.withLock { count } }
        func add() { lock.withLock { count += 1 } }
    }

    struct BrokenAsset: Error, CustomStringConvertible {
        var description: String { "malformed asset" }
    }

    /// The error Core AI raises when the engine has no program slot free.
    struct TransientRefusal: Error, CustomStringConvertible {
        var description: String {
            "Error Domain=com.apple.appleneuralengine Code=54 \"Program load failed — no ANE resources (transient; retry)\""
        }
    }

    struct KernelRefusal: Error, CustomStringConvertible {
        var description: String { "KernelError: the engine is held by another process" }
    }

    enum LadderFault: Sendable { case transient, broken, kernel }

    enum LadderEnd: Sendable, Equatable { case placed(ComputePlacement), threw(EncoderError) }

    struct LadderRow: Sendable, CustomTestStringConvertible {
        let name: String
        let rule: ModelProcessPolicy.EngineRefusalRule
        let faults: [ComputePlacement.Unit: [LadderFault]]
        let attempts: [ComputePlacement.Unit]
        let end: LadderEnd
        let notes: Int
        var testDescription: String { name }
    }

    static let code54 =
        "Error Domain=com.apple.appleneuralengine Code=54 \"Program load failed — no ANE resources (transient; retry)\""
    static let kernelError = "KernelError: the engine is held by another process"

    /// What the engine does with a re-attempt from the CPU.
    enum CPUReattempt: CaseIterable, Sendable { case accepts, broken, refusedUnderWait }

    func ladderWaiting() async -> ModelCompileAhead.Waiting? {
        await #expect(throws: ModelCompileAhead.Waiting.self) {
            try await ModelCompileAhead.capturingMissing {
                try await ModelComputeLadder.load(model: "m", preferring: .neuralEngine, recordingIn: ModelPlacements(),
                                                  entry: { _ in .missing }) { _ in 0 }
            }
        }
    }

    struct IdleEncoder: SpanEncoder {
        var spec: EncoderModelSpec { .floor }
        func encodeQuery(_ text: String) async throws -> [Float] { [] }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] { [] }
    }

    enum AbsentAsset: CaseIterable, Sendable { case noAssets, noFileAtURL }

    actor PlacementBox {
        var placement: ComputePlacement?
        func put(_ placement: ComputePlacement) { self.placement = placement }
    }
}
