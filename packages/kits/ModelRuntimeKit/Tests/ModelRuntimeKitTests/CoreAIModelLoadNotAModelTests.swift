#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
@testable import ModelRuntimeKit
import Testing
@testable import ModelRuntimeKitProviders

extension CoreAIModelLoadTests {
    struct NotAModelRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let capturing: Bool
        let reads: Set<ModelComputeUnit>
        let opens: Int
        let missing: [ModelComputeUnit]
    }

    @Test("a file that is not a model ends the load as an asset mismatch", arguments: [
        NotAModelRow(testDescription: "captured walk skips the missing engine, the GPU open ends it, the engine queued",
                     capturing: true, reads: [.gpu], opens: 1, missing: [.neuralEngine]),
        NotAModelRow(testDescription: "no capture: every rung fails the same way", capturing: false,
                     reads: [.neuralEngine, .gpu], opens: 3, missing: []),
    ])
    func aNotAModelEndsAsAssetMismatch(_ row: NotAModelRow) async throws {
        let (url, cache) = try hashedAsset(entryInPlace: true)
        defer { try? FileManager.default.removeItem(at: cache.deletingLastPathComponent()) }
        let opens = UnitLog(), load = {
            try await CoreAIModelLoad.load([url], name: "member", preferring: .neuralEngine,
                                           recordingIn: ModelPlacements(), rule: .fallBack, gpuFirst: [], startUnit: nil,
                                           refusedInProcess: { false }, cacheRoot: cache,
                                           opening: { options -> String in
                                               opens.append(options); throw CoreAILoadErrorKind.notAModel.error
                                           }, loading: { $0 })
        }
        let missing: [ModelComputeUnit] = try await withEngineGuard(nil) {
            try await CoreAIModelLoad.$unitEntryReader.withValue({ _, unit in row.reads.contains(unit) }) {
                guard row.capturing else {
                    await #expect(throws: RuntimeFailure.assetMismatch) { try await load() }
                    return []
                }
                let scoped = await ModelCompileAhead.capturingMissing {
                    await #expect(throws: RuntimeFailure.assetMismatch) { try await load() }
                }
                return scoped.missing
            }
        }
        #expect(opens.count == row.opens && missing == row.missing)
    }
}
#endif
