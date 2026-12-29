#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

extension CoreAIModelLoadTests {
    struct OnEngineRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let error: @Sendable () -> any Error
        var failing = Int.max
        var guarded = false
        var value: String? = nil
        let calls: Int
        let waits: [Duration]
    }

    static let gpuMarkerText = "ANE load failed! Full compile with ANE as preferred device failed"

    @Test("loadOnEngine retries only waiting-load refusals, always on the engine", arguments: [
        OnEngineRow(testDescription: "ModelEngineRefusal", error: { ModelEngineRefusal(model: "m", reason: "busy") },
                    calls: 3, waits: [.milliseconds(500), .milliseconds(1500)]),
        OnEngineRow(testDescription: "transient NSError", error: { NSError(domain: "com.apple.CoreAI", code: 54,
                    userInfo: [NSLocalizedDescriptionKey: "no ANE resources (transient)"]) },
                    calls: 3, waits: [.milliseconds(500), .milliseconds(1500)]),
        OnEngineRow(testDescription: "KernelError text", error: { NSError(domain: "CoreAI.KernelError", code: 7) },
                    calls: 3, waits: [.milliseconds(500), .milliseconds(1500)]),
        OnEngineRow(testDescription: "CompileRefused", error: { CompileRefused() },
                    calls: 3, waits: [.milliseconds(500), .milliseconds(1500)]),
        OnEngineRow(testDescription: "explicit guard refuses once", error: { CompileRefused() }, failing: 0,
                    guarded: true, value: "engine", calls: 2, waits: [.milliseconds(500)]),
        OnEngineRow(testDescription: "refusal with GPU marker", error: { ModelEngineRefusal(model: "m", reason: gpuMarkerText) },
                    calls: 1, waits: []),
        OnEngineRow(testDescription: "transient with GPU marker", error: { NSError(domain: "com.apple.CoreAI", code: 54,
                    userInfo: [NSLocalizedDescriptionKey: "transient: " + gpuMarkerText]) }, calls: 1, waits: []),
        OnEngineRow(testDescription: "CancellationError", error: { CancellationError() }, calls: 1, waits: []),
        OnEngineRow(testDescription: "plain NSError", error: { NSError(domain: "com.apple.CoreAI", code: 1,
                    userInfo: [NSLocalizedDescriptionKey: "load failed"]) }, calls: 1, waits: []),
        OnEngineRow(testDescription: "purge sentinel", error: { NSError(domain: "Foundation._GenericObjCError", code: 0) },
                    calls: 1, waits: []),
    ])
    func loadOnEngineRetries(_ row: OnEngineRow) async throws {
        let url = try coreAILoadAsset(), cacheRoot = try coreAILoadAsset().deletingLastPathComponent()
        defer { for dir in [url.deletingLastPathComponent(), cacheRoot] { try? FileManager.default.removeItem(at: dir) } }
        let scripted = row.guarded ? ScriptedGuard(refuses: false, refusingCalls: 1) : nil
        let seen = Mutex<[SpecializationOptions]>([]), waits = Mutex<[Duration]>([])
        let refusedBefore = ModelProcessPolicy.engineRefusedInProcess
        let result: Result<String, any Error>
        do {
            result = .success(try await CoreAIModelLoad.$engineRetryWait.withValue({ d in waits.withLock { $0.append(d) } }) {
                try await CoreAIModelLoad.loadOnEngine([url], by: scripted, cacheRoot: cacheRoot,
                                                       engineRetryDelays: [.milliseconds(500), .milliseconds(1500)]) { options in
                    let call = seen.withLock { $0.append(options); return $0.count }
                    if call <= row.failing { throw row.error() }
                    return "engine"
                }
            })
        } catch {
            result = .failure(error)
        }
        if let value = row.value {
            #expect(try result.get() == value)
        } else if case .failure(let thrown) = result {
            #expect(ObjectIdentifier(type(of: thrown)) == ObjectIdentifier(type(of: row.error())))
            #expect(String(describing: thrown) == String(describing: row.error()))
        } else {
            Issue.record("expected the raw error, got \(result)")
        }
        #expect(seen.withLock { $0 } == Array(repeating: SpecializationOptions(preferredComputeUnitKind: .neuralEngine),
                                              count: row.calls))
        #expect(waits.withLock { $0 } == row.waits)
        #expect(scripted?.assets ?? [] == (row.guarded ? [url, url] : []))
        #expect(ModelProcessPolicy.engineRefusedInProcess == refusedBefore)
    }
}
#endif
