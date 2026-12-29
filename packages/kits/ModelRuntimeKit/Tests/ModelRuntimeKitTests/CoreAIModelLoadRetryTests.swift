#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

extension CoreAIModelLoadTests {
    struct RetryRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let refuses: Bool
        let refusingCalls: Int
        let delays: [Duration]?
        let rule: ModelProcessPolicy.EngineRefusalRule
        let value: String?
        let units: [ModelComputeUnit]
        let calls: Int
        let waits: [Duration]
        let notes: Int
    }

    @Test("engine refusals retry before leaving the rung", arguments: [
        RetryRow(testDescription: "first refusal then success", refuses: false, refusingCalls: 1,
                 delays: [.milliseconds(500), .milliseconds(1500)], rule: .fallBack,
                 value: "engine", units: [.neuralEngine], calls: 2, waits: [.milliseconds(500)], notes: 0),
        RetryRow(testDescription: "exhausted then GPU", refuses: true, refusingCalls: 0,
                 delays: [.milliseconds(500), .milliseconds(1500)], rule: .fallBack,
                 value: "gpu", units: [.gpu], calls: 3, waits: [.milliseconds(500), .milliseconds(1500)], notes: 0),
        RetryRow(testDescription: "exhausted under wait", refuses: true, refusingCalls: 0,
                 delays: [.milliseconds(500), .milliseconds(1500)], rule: .wait,
                 value: nil, units: [], calls: 3, waits: [.milliseconds(500), .milliseconds(1500)], notes: 1),
        RetryRow(testDescription: "default has no retries", refuses: true, refusingCalls: 0,
                 delays: nil, rule: .fallBack, value: "gpu", units: [.gpu], calls: 1, waits: [], notes: 0),
    ], [false, true])
    func engineRefusalRetries(_ row: RetryRow, multipleAssets: Bool) async throws {
        let url = try coreAILoadAsset(), other = try coreAILoadAsset()
        defer { for asset in [url, other] { try? FileManager.default.removeItem(at: asset.deletingLastPathComponent()) } }
        let tried = multipleAssets ? [url, other] : [url]
        let scripted = ScriptedGuard(refuses: row.refuses, refusingCalls: row.refusingCalls)
        let placements = ModelPlacements(), waits = Mutex<[Duration]>([])
        var notes = 0
        let compile: (SpecializationOptions) async throws -> String = { _ in scripted.inside ? "engine" : "gpu" }
        let result: Result<String, any Error> = await withEngineGuard(scripted) {
            let load: () async throws -> String = {
                if let delays = row.delays {
                    if multipleAssets {
                        return try await CoreAIModelLoad.load(
                            [url, other], name: "member", preferring: .neuralEngine, recordingIn: placements,
                            rule: row.rule, gpuFirst: [], startUnit: nil, refusedInProcess: { false },
                            noteRefusal: { notes += 1 }, engineRetryDelays: delays, compile)
                    }
                    return try await CoreAIModelLoad.load(
                        url, name: "member", preferring: .neuralEngine, recordingIn: placements,
                        rule: row.rule, gpuFirst: [], startUnit: nil, refusedInProcess: { false },
                        noteRefusal: { notes += 1 }, engineRetryDelays: delays, compile)
                }
                if multipleAssets {
                    return try await CoreAIModelLoad.load(
                        [url, other], name: "member", preferring: .neuralEngine, recordingIn: placements,
                        rule: row.rule, gpuFirst: [], startUnit: nil, refusedInProcess: { false },
                        noteRefusal: { notes += 1 }, compile)
                }
                return try await CoreAIModelLoad.load(
                    url, name: "member", preferring: .neuralEngine, recordingIn: placements,
                    rule: row.rule, gpuFirst: [], startUnit: nil, refusedInProcess: { false },
                    noteRefusal: { notes += 1 }, compile)
            }
            do {
                return .success(try await CoreAIModelLoad.$engineRetryWait.withValue({ duration in
                    waits.withLock { $0.append(duration) }
                }) { try await load() })
            } catch {
                return .failure(error)
            }
        }
        if let value = row.value {
            #expect(try result.get() == value)
        } else {
            #expect(throws: ModelEngineRefusal.self) { try result.get() }
        }
        #expect(placements.all().map(\.unit) == row.units)
        #expect(scripted.assets == Array(repeating: tried, count: row.calls).flatMap { $0 })
        #expect(waits.withLock { $0 } == row.waits)
        #expect(notes == row.notes)
    }
}
#endif
