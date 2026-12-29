#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import Synchronization
import Testing
import ModelRuntimeKit
import ModelRuntimeKitProviders

private final class PurgeRetryGuard: CoreAIEngineCompileGuard {
    private let counts = Mutex((compiles: 0, retries: 0))

    var compiles: Int { counts.withLock { $0.compiles } }
    var retries: Int { counts.withLock { $0.retries } }

    func compile<T>(_ asset: URL, _ load: () async throws -> T) async throws -> T {
        counts.withLock { $0.compiles += 1 }
        do {
            return try await load()
        } catch {
            let nsError = error as NSError
            guard nsError.domain == "Foundation._GenericObjCError", nsError.code == 0 else { throw error }
            counts.withLock { $0.retries += 1 }
            return try await load()
        }
    }
}

@Suite("Core AI model function-load purge", .serialized, .processQuiet(.exclusive),
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_COL_SMALL_COREAI_ASSET"] != nil))
struct CoreAIModelLoadPurgeLiveTests {
    @Test func functionLoadPurgeRetriesOnNeuralEngine() async throws {
        let env = ProcessInfo.processInfo.environment
        let asset = URL(fileURLWithPath: try #require(env["MOOT_COL_SMALL_COREAI_ASSET"]), isDirectory: true)
        let scripted = PurgeRetryGuard()
        let saved = CoreAIModelLoad.engineGuard
        CoreAIModelLoad.engineGuard = scripted
        defer { CoreAIModelLoad.engineGuard = saved }
        let placements = ModelPlacements()
        let calls = Mutex(0)

        let loaded = try await CoreAIModelLoad.model(contentsOf: asset, preferring: .neuralEngine,
                                                     name: "col-small-purge-live", recordingIn: placements) { model in
            let call = calls.withLock { $0 += 1; return $0 }
            if call == 1 { throw NSError(domain: "Foundation._GenericObjCError", code: 0) }
            let embed = try model.loadFunction(named: "embed_l512")
            let encode = try model.loadFunction(named: "encode_l512")
            return embed != nil && encode != nil
        }

        #expect(scripted.compiles == 1)
        #expect(scripted.retries == 1)
        #expect(calls.withLock { $0 } == 2)
        #expect(loaded == true)
        #expect(placements.all() == [ModelPlacement(model: "col-small-purge-live", requestedUnit: .neuralEngine,
                                                    unit: .neuralEngine, fallbackReason: nil)])
    }
}
#endif
