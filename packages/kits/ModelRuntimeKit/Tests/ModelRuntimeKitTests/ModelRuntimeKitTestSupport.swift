import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

#if os(macOS) && canImport(CoreAI)
import CoreAI
import Synchronization
@testable import ModelRuntimeKitProviders

final class PurgeDeletions: Sendable {
    let names = Mutex<[String]>([])
}

enum PurgeScript: Sendable {
    case errors([CoreAILoadErrorKind])
    case staleEntry
}

struct PurgeRow: Sendable, CustomTestStringConvertible {
    let testDescription: String
    let script: PurgeScript
    let flags: Int64
    let outcome: ModelUnitCompile.Outcome?
    let options: [SpecializationOptions]
    let deleted: [String]
}

struct CompileRefused: Error, CustomStringConvertible {
    var description: String { "the Neural Engine refused the compile of model.aimodel (transient)" }
}

struct MarkedRefusal: CoreAIMarkedRefusal, CustomStringConvertible {
    let markers: [String]
    var description: String { "the Neural Engine refused the compile of model.aimodel (transient; retry later)" }
}

final class ScriptedGuard: CoreAIEngineCompileGuard {
    let refuses: Bool
    let refusingCalls: Int
    private let calls = Mutex<[URL]>([])
    private let running = Mutex<[URL]>([])
    let refusingAsset: URL?

    init(refuses: Bool, refusingAsset: URL? = nil, refusingCalls: Int = 0) {
        self.refuses = refuses
        self.refusingAsset = refusingAsset
        self.refusingCalls = refusingCalls
    }

    var count: Int { calls.withLock { $0.count } }
    var assets: [URL] { calls.withLock { $0 } }
    var activeAssets: [URL] { running.withLock { $0 } }
    var inside: Bool { !activeAssets.isEmpty }

    func compile<T>(_ asset: URL, _ load: () async throws -> T) async throws -> T {
        let callIndex = calls.withLock { calls in
            let index = calls.count
            calls.append(asset)
            return index
        }
        running.withLock { $0.append(asset) }
        defer { running.withLock { $0.removeLast() } }
        let value = try await load()
        if asset == refusingAsset {
            throw NSError(domain: "com.apple.CoreAI", code: 54,
                          userInfo: [NSLocalizedDescriptionKey: "no ANE resources (transient; retry)"])
        }
        if refuses || callIndex < refusingCalls { throw CompileRefused() }
        return value
    }
}

final class UnitLog: Sendable {
    private let value = Mutex(0)
    var count: Int { value.withLock { $0 } }
    @discardableResult func append(_ options: SpecializationOptions) -> Int { value.withLock { $0 += 1; return $0 } }
}

func coreAILoadAsset() throws -> URL {
    let url = FileManager.default.temporaryDirectory.appendingPathComponent("ladder-\(UUID().uuidString)/model.aimodel")
    try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    return url
}

func withEngineGuard<T>(_ scripted: ScriptedGuard?, _ body: () async throws -> T) async rethrows -> T {
    let saved = CoreAIModelLoad.engineGuard
    CoreAIModelLoad.engineGuard = scripted
    defer { CoreAIModelLoad.engineGuard = saved }
    return try await body()
}

enum CoreAILoadErrorKind: Sendable {
    case purge, refusal, other, notAModel

    var error: NSError {
        switch self {
        case .purge: NSError(domain: "Foundation._GenericObjCError", code: 0)
        case .refusal: NSError(domain: "com.apple.CoreAI", code: 54, userInfo: [NSLocalizedDescriptionKey:
            "no ANE resources (transient; retry)"])
        case .other: NSError(domain: "com.apple.CoreAI", code: 1, userInfo: [NSLocalizedDescriptionKey: "load failed"])
        case .notAModel: NSError(domain: "CoreAIDelegates.AIModelCacheError", code: 3, userInfo: [NSLocalizedDescriptionKey:
            "failedToSpecialize(\"Asset at /tmp/model.aimodel is malformed: Missing hash file\")"])
        }
    }
}

let hashedAssetHex = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"

func hashedAsset(entryInPlace: Bool) throws -> (asset: URL, cache: URL) {
    let fm = FileManager.default, root = fm.temporaryDirectory.appendingPathComponent("ladder-\(UUID().uuidString)")
    let asset = root.appendingPathComponent("model.aimodel"), cache = root.appendingPathComponent("cache")
    try fm.createDirectory(at: asset, withIntermediateDirectories: true)
    try Data((0..<32).map { UInt8($0) }).write(to: asset.appendingPathComponent("main.hash"))
    try fm.createDirectory(at: cache.appendingPathComponent("25A1/mootai/\(hashedAssetHex)"), withIntermediateDirectories: true)
    if entryInPlace {
        let own = "\(CoreAICompiledCache.currentOSVersion)/\(CoreAICompiledCache.cacheFolderName())/\(hashedAssetHex)"
        try fm.createDirectory(at: cache.appendingPathComponent(own), withIntermediateDirectories: true)
    }
    return (asset, cache)
}
#endif

struct EngineSaidNo: Error, CustomStringConvertible {
    var description: String { "engine said no" }
}

final class ByModelLoadLog: @unchecked Sendable {
    var units: [ModelComputeUnit] = []
}

func validDescriptor(_ revision: String = "r") throws -> ModelPackageDescriptor {
    try ModelPackageDescriptor(packageID: "", checkpointRevision: revision, assets: [], tokenizerHash: "",
        architecture: "a", precision: "p", backendABI: "b", adapterVersion: "v",
        supportedTaskKinds: ["classification"], languages: [], inputLimit: 1, outputLimit: 0,
        installedBytes: 0, estimatedPeakBytes: 1).identified()
}

func expectLoadFailure(_ failure: any Error, expected: RuntimeFailure) async throws {
    struct Refusing: ModelRuntimeBackendFactory {
        let failure: any Error
        func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend { throw failure }
    }
    let files = try PackageFiles()
    defer { files.remove() }
    let descriptor = try files.descriptor()
    let manager = ModelRuntimeManager(limitBytes: 1 << 30, hostPolicy: .worker, factory: Refusing(failure: failure))
    try await manager.register(descriptor: descriptor)
    let lease = try await manager.reserve(request: reserve("load-failure", package: descriptor.packageID, bytes: 0))
    await #expect(throws: expected) { _ = try await manager.session(packageID: descriptor.packageID, reservation: lease) }
    await manager.release(reservation: lease)
}

actor RefusingRunFactory: ModelRuntimeBackendFactory {
    private let backend: RefusingRunBackend
    private var loads = 0

    init(backend: RefusingRunBackend = RefusingRunBackend(packageID: "fixture")) { self.backend = backend }
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        loads += 1
        return backend
    }
    func loadCount() -> Int { loads }
}

struct DeadWireEncoder: HostedSpanEncoder {
    let dead: Bool
    func encode(_ texts: [String], as kind: HostedTextKind) async throws -> [[Float]] { throw EngineSaidNo() }
    func hostedPlacement() async -> HostedPlacement? { HostedPlacement(unit: .neuralEngine) }
    func isDead() async -> Bool { dead }
}

struct DeadWireScorer: HostedPairScorer {
    let dead: Bool
    func score(query: String, passages: [String]) async throws -> [Float] { throw EngineSaidNo() }
    func hostedPlacement() async -> HostedPlacement? { HostedPlacement(unit: .neuralEngine) }
    func isDead() async -> Bool { dead }
}

struct RefusingSpanEncoder: HostedSpanEncoder {
    func encode(_ texts: [String], as kind: HostedTextKind) async throws -> [[Float]] {
        throw ModelEngineRefusal(model: "k", reason: "refused on run")
    }
    func hostedPlacement() async -> HostedPlacement? { HostedPlacement(unit: .neuralEngine) }
}

struct RecheckLowerEncoder: HostedSpanEncoder {
    func encode(_ texts: [String], as kind: HostedTextKind) async throws -> [[Float]] { [[1]] }
    func hostedPlacement() async -> HostedPlacement? { HostedPlacement(unit: .gpu, fallbackReason: "lower") }
}

struct RefusingPairScorer: HostedPairScorer {
    func score(query: String, passages: [String]) async throws -> [Float] {
        throw ModelEngineRefusal(model: "k", reason: "refused on run")
    }
    func hostedPlacement() async -> HostedPlacement? { HostedPlacement(unit: .neuralEngine) }
}

func refusalClassification() -> ClassificationRequest {
    ClassificationRequest(requestID: UUID(), text: "x", labels: [RuntimeLabel(id: "a", text: "A")],
        multiLabel: false, taskRecipe: "fixture", limit: 1, deadline: Date(timeIntervalSinceNow: 60))
}

actor RefusingRunBackend: ModelRuntimeBackend {
    private let packageID: String
    private let classifyGate: RefusalGate?
    private let unloadGate: RefusalGate?
    private var unloadCount = 0

    init(packageID: String, classifyGate: RefusalGate? = nil, unloadGate: RefusalGate? = nil) {
        self.packageID = packageID; self.classifyGate = classifyGate; self.unloadGate = unloadGate
    }
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        await classifyGate?.wait()
        throw ModelEngineRefusal(model: packageID, reason: "refused on run")
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        throw ModelEngineRefusal(model: packageID, reason: "refused on run")
    }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async { unloadCount += 1; await unloadGate?.wait() }
    func unloadCalls() -> Int { unloadCount }
}

actor RefusalBackendSequence {
    private let first: RefusingRunBackend
    private let second: RefusingRunBackend
    private var loads = 0
    init(first: RefusingRunBackend, second: RefusingRunBackend) { self.first = first; self.second = second }
    func next() -> RefusingRunBackend {
        loads += 1
        return loads == 1 ? first : second
    }
}

actor WireLoadCounter {
    private(set) var count = 0
    func increment() { count += 1 }
}

actor StepLog {
    private(set) var events: [String] = []
    private(set) var peak = 0
    private var inside = 0

    func enter(_ id: Int) {
        inside += 1
        peak = max(peak, inside)
        events.append("in:\(id)")
    }

    func leave(_ id: Int) {
        inside -= 1
        events.append("out:\(id)")
    }
}
