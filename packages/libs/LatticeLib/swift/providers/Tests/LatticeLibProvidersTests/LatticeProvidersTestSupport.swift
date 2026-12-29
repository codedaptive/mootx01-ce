import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders
@testable import LatticeLibProviders
#if os(macOS) && canImport(CoreAI)
import CoreAI
#endif

/// Shared conformance vectors, for the `lattice-lib-providers` crate to run too.
enum LatticeProvidersTestSupport {
    static let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().appendingPathComponent("Tests/Conformance")

    struct PromptVector: Decodable, Sendable {
        struct Case: Decodable, Sendable {
            let name: String; let labels: [String]; let text: String; let ids: [Int32]; let special_tokens_mask: [Int]
        }
        struct WindowCase: Decodable, Sendable {
            let `case`: String; let limit: Int; let windows: [[Int32]]?; let label_spans: [[[Int]]]?; let error: String?
        }
        struct Windows: Decodable, Sendable { let cases: [WindowCase] }
        let tokenizer: String; let label_names: [String]; let cases: [Case]; let windows: Windows
    }
    struct SelectorVector: Decodable, Sendable {
        struct Marker: Decodable, Sendable {
            struct Case: Decodable, Sendable { let text: String; let labels: [String]; let reject: Bool }
            let cases: [Case]
        }
        struct Scoring: Decodable, Sendable {
            struct Case: Decodable, Sendable {
                let name: String; let prompt_case: String; let limit: Int; let label_capacity: Int
                let temperature: Double; let window_logits: [[Float]]; let probabilities: [Double]
            }
            let cases: [Case]
        }
        let runtime_markers: Marker; let scoring: Scoring
    }
    static let prompts: PromptVector = load("gliclass_prompt_ids_v1.json")
    static let selector: SelectorVector = load("gliclass_selector_v1.json")
    private static func load<T: Decodable>(_ name: String) -> T {
        do { return try JSONDecoder().decode(T.self, from: Data(contentsOf: conformance.appendingPathComponent(name))) }
        catch { fatalError("Cannot load conformance fixture \(name): \(error)") }
    }
    private static let sharedEncoder = Result {
        try LatticePromptEncoder(tokenizerURL: conformance.appendingPathComponent("gliclass_tokenizer_v1.json"))
    }
    static func encoder() throws -> LatticePromptEncoder { try sharedEncoder.get() }

    static func request(labels: [String], text: String) -> ClassificationRequest {
        ClassificationRequest(requestID: UUID(), text: text,
            labels: labels.enumerated().map { RuntimeLabel(id: "l\($0.offset)", text: $0.element) },
            multiLabel: true, taskRecipe: "test", limit: max(labels.count, 1), deadline: .distantFuture)
    }
}

actor StubScorer: LatticeWindowScorer {
    private let logits: [[Float]]
    private(set) var windows: [LatticeClassifierWindow] = []
    init(logits: [[Float]]) { self.logits = logits }
    func logits(for window: LatticeClassifierWindow) async throws -> [Float] {
        windows.append(window)
        return windows.count <= logits.count ? logits[windows.count - 1]
            : Array(repeating: 0, count: window.labelSpans.count)
    }
    func unload() async {}
}

final class LatticeOffPoolExecutor: TaskExecutor {
    func enqueue(_ job: consuming ExecutorJob) {
        let unownedJob = UnownedJob(job)
        let thread = Thread { unownedJob.runSynchronously(on: self.asUnownedTaskExecutor()) }
        thread.name = "LatticeOffPool"
        thread.start()
    }
}
private let latticeOffPoolExecutor = LatticeOffPoolExecutor()
func runOffPool<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
    try await withTaskExecutorPreference(latticeOffPoolExecutor) { try await body() }
}

#if os(macOS) && canImport(CoreAI)
enum LoadSentinel: Error, Equatable { case stopped }
actor LoadRecorder {
    struct Call: Equatable { let url: URL; let unit: ModelComputeUnit; let name: String }
    private(set) var calls: [Call] = []
    func record(_ url: URL, _ unit: ModelComputeUnit, _ name: String) {
        calls.append(Call(url: url, unit: unit, name: name))
    }
}

extension LatticeProvidersTestSupport {
    static func descriptor(architecture: String, tasks: Set<String>, assets: [URL],
                           precision: String = "fp16") -> ModelPackageDescriptor {
        ModelPackageDescriptor(packageID: "p", checkpointRevision: "r",
            assets: assets.map { ModelAsset(name: $0.lastPathComponent, path: $0.path, sha256: String(repeating: "0", count: 64), bytes: 1) },
            tokenizerHash: "", architecture: architecture, precision: precision, backendABI: "coreai-gliclass-v1",
            adapterVersion: "1", supportedTaskKinds: tasks, languages: ["en"], inputLimit: 65_536,
            outputLimit: 0, installedBytes: 1, estimatedPeakBytes: 1)
    }

    struct ArrayRead: Equatable, Sendable {
        let scalar: CoreAIScalar
        let shape: [Int]
        let values: [Double]
    }

    static func read(_ array: NDArray) -> ArrayRead? {
        guard case .float16 = array.scalarType, let view = array.view(as: Float16.self).contiguousElements else {
            return nil
        }
        return ArrayRead(scalar: .float16, shape: array.shape, values: (0..<view.count).map { Double(view[$0]) })
    }
}
#endif
