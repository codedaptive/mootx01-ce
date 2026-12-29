#if os(macOS) && canImport(CoreAI)
import CoreAI
import CryptoKit
import FactExtractionKit
@testable import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Testing

/// The finder members' Neural Engine forms: the Int16 id narrowing, the
/// padded fp16 output read and each form's unit (the Arctic id forms'
/// inputs are in `ArcticIDFormTests`).
@Suite("finder engine forms")
struct FinderEngineFormTests {
    @Test("outputs pad to a multiple of 32")
    func paddedCount() {
        #expect(EngineOutput.paddedCount(1) == 32)
        #expect(EngineOutput.paddedCount(19) == 32)
        #expect(EngineOutput.paddedCount(32) == 32)
        #expect(EngineOutput.paddedCount(33) == 64)
    }

    @Test("the leading values of a padded fp16 output are read; another width or type is refused")
    func leadingRead() throws {
        let values: [Float16] = (0..<32).map { (i: Int) -> Float16 in Float16(i) / 4 }
        let read: [Float] = try EngineOutput.leading(NDArray(scalars: values, shape: [1, 32]), count: 19)
        let expectedRead: [Float] = (0..<19).map { (i: Int) -> Float in Float(i) / 4 }
        #expect(read == expectedRead)
        #expect(throws: RuntimeFailure.inferenceFailed) { () throws -> [Float] in
            try EngineOutput.leading(NDArray(scalars: [Float16](values.prefix(19)), shape: [1, 19]), count: 19)
        }
        #expect(throws: RuntimeFailure.inferenceFailed) { () throws -> [Float] in
            try EngineOutput.leading(NDArray(scalars: values.map { (v: Float16) -> Float in Float(v) }, shape: [1, 32]),
                                     count: 19)
        }
    }

    @Test("ids narrow to Int16 only inside 0...32767")
    func int16IDs() throws {
        #expect(try EngineOutput.int16IDs([0, 101, 30_521, 32_767]) == [0, 101, 30_521, 32_767])
        #expect(throws: RuntimeFailure.inferenceFailed) { try EngineOutput.int16IDs([32_768]) }
        #expect(throws: RuntimeFailure.inferenceFailed) { try EngineOutput.int16IDs([-1]) }
    }

    @Test("a missing asset fails at once with unavailableBackend, on no unit")
    func missingAssetFailsAtOnce() async {
        let missing = FileManager.default.temporaryDirectory.appendingPathComponent("absent-\(UUID().uuidString).aimodel")
        let placements = ModelPlacements()
        await #expect(throws: RuntimeFailure.unavailableBackend) {
            _ = try await CoreAIModelLoad.model(contentsOf: missing, preferring: .neuralEngine, name: "missing",
                                                recordingIn: placements)
        }
        // No rung was tried, so nothing was placed.
        #expect(placements.all().isEmpty)
    }

    @Test("finder members prefer the Neural Engine; the float32 graphs prefer the GPU")
    func units() {
        #expect(ArcticGraphForm.finderMember.unit == .neuralEngine)
        #expect(ArcticGraphForm.standalone.unit == .gpu)
        #expect(CoreAIRuntimeClassifierFactory.preferredUnit == .neuralEngine)
    }

    @Test("GLiClass refuses a descriptor without a member manifest")
    func gliclassMissingManifest() async throws {
        let root = try FactFinderPackageConformanceTests.package()
        defer { try? FileManager.default.removeItem(at: root) }
        let member = root.appendingPathComponent("fact_gliclass_plain_s42")
        let model = member.appendingPathComponent("selector.aimodel")
        let tokenizer = member.appendingPathComponent("tokenizer.json")
        try Data("not a model".utf8).write(to: model)
        try Data(contentsOf: GliclassSelectorConformanceTests.conformance
            .appendingPathComponent("gliclass_tokenizer_v1.json")).write(to: tokenizer)
        let assets = try [model, tokenizer].map { url in
            let data = try Data(contentsOf: url)
            return ModelAsset(name: url.lastPathComponent, path: url.path,
                sha256: SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined(), bytes: Int64(data.count))
        }
        let descriptor = ModelPackageDescriptor(packageID: "p", checkpointRevision: "r", assets: assets,
            tokenizerHash: "", architecture: "gliclass-coreai", precision: "fp16", backendABI: "coreai-gliclass-v1",
            adapterVersion: "1", supportedTaskKinds: ["classification"], languages: ["en"], inputLimit: 65_536,
            outputLimit: 0, installedBytes: 1, estimatedPeakBytes: 1)
        await #expect(throws: RuntimeFailure.unsupportedPackage) {
            try await CoreAIRuntimeClassifierFactory(modelURL: model, tokenizerURL: tokenizer).load(descriptor: descriptor)
        }
    }

    @Test("a GLiClass window pads ids with the pad id, marks segments from the separator, averages each label's span and masks the text tokens",
          arguments: [(false, nil), (true, [0, 0, 0, 0, 0, 1, 1, 0])] as [(Bool, [Float16]?)])
    func gliclassInputs(textFeatures: Bool, expectedTextMask: [Float16]?) throws {
        let shape = GliclassRuntimeShape(labelCapacity: 2, sequenceLength: 8, temperature: 1, classTokenPooling: .average)
        let windowIDs: [Int32] = [1, 50_368, 7, 50_368, 8, 50_369, 9]
        let labelSpans: [Range<Int>] = [1..<3, 3..<5]
        let window = GliclassWindow(ids: windowIDs, labelSpans: labelSpans, separator: 5)
        let inputs = try GliclassWindowInputs(window: window, shape: shape, pad: 50_283, textFeatures: textFeatures)
        let expectedIDs: [Int32] = [1, 50_368, 7, 50_368, 8, 50_369, 9, 50_283]
        #expect(inputs.ids == expectedIDs)
        #expect(inputs.realTokens == 7)
        let expectedSegments: [Int32] = [0, 0, 0, 0, 0, 1, 1, 1]
        #expect(inputs.segments == expectedSegments)
        let expectedPool: [Float] = [0, 0.5, 0.5, 0, 0, 0, 0, 0, 0, 0, 0, 0.5, 0.5, 0, 0, 0]
        #expect(inputs.pool == expectedPool)
        #expect(inputs.textMask == expectedTextMask)
        let expectedMask: [Float16] = [1, 1, 1, 1, 1, 1, 1, 0]
        #expect(EngineOutput.mask(real: 7, length: 8) == expectedMask)
        #expect(throws: RuntimeFailure.inferenceFailed) { () throws -> GliclassWindowInputs in
            try GliclassWindowInputs(window: window, shape: GliclassRuntimeShape(labelCapacity: 1, sequenceLength: 8, temperature: 1,
                classTokenPooling: .average), pad: 50_283, textFeatures: textFeatures)
        }
    }
}

enum FinderEngineLive {
    static let packageKey = "MOOT_KGF_FINDERS_PACKAGE"
    static var package: URL? {
        guard let path = ProcessInfo.processInfo.environment[packageKey], !path.isEmpty else { return nil }
        return URL(fileURLWithPath: path, isDirectory: true)
    }

    struct Reference: Decodable {
        struct Group: Decodable {
            let send: [String]
            let probabilities: [String: [String: Double]]
        }
        struct Span: Decodable {
            let rowID: String, spanIndex: Int, text: String
            let groups: [String: Group]
            enum CodingKeys: String, CodingKey { case rowID = "row_id", spanIndex = "span_index", text, groups }
        }
        let spans: [Span]
    }

    static func descriptor(_ directory: URL, member: FactFinderMember) throws -> ModelPackageDescriptor {
        var assets = try files(in: directory.appendingPathComponent("selector.aimodel"))
        let arctic = try member == .gliclass ? nil : ArcticMemberTokenizer.File.present(in: directory)
        let tokenizer = arctic?.name ?? "tokenizer.json"
        let side = member == .gliclass ? [tokenizer, GliclassMemberManifest.fileName] : [tokenizer, ArcticMemberManifest.fileName]
        for name in side { assets.append(try asset(directory.appendingPathComponent(name), name: name)) }
        let installed = assets.reduce(Int64(0)) { $0 + $1.bytes }
        let draft = ModelPackageDescriptor(packageID: "",
            checkpointRevision: assets.first { $0.name == GliclassMemberManifest.fileName }!.sha256, assets: assets,
            tokenizerHash: arctic == .vocabTxt ? "" : assets.first { $0.name == tokenizer }!.sha256,
            architecture: member == .gliclass ? "gliclass-coreai" : "arctic-finder-member-coreai", precision: "fp16",
            backendABI: member == .gliclass ? "coreai-gliclass-v1" : ArcticMemberManifest.architectureName,
            adapterVersion: "kgf-finders-selected-tiny-v2", supportedTaskKinds: ["classification"], languages: ["en"],
            inputLimit: 64 * 1024, outputLimit: 0, installedBytes: installed, estimatedPeakBytes: installed * 3 + 268_435_456)
        return ModelPackageDescriptor(packageID: try draft.derivedPackageID(),
            checkpointRevision: draft.checkpointRevision, assets: draft.assets, tokenizerHash: draft.tokenizerHash,
            architecture: draft.architecture, precision: draft.precision, backendABI: draft.backendABI,
            adapterVersion: draft.adapterVersion, supportedTaskKinds: draft.supportedTaskKinds,
            languages: draft.languages, inputLimit: draft.inputLimit, outputLimit: draft.outputLimit,
            installedBytes: draft.installedBytes, estimatedPeakBytes: draft.estimatedPeakBytes)
    }

    private static func files(in root: URL) throws -> [ModelAsset] {
        guard let enumerator = FileManager.default.enumerator(at: root, includingPropertiesForKeys: [.isRegularFileKey])
        else { throw RuntimeFailure.assetMismatch }
        var assets: [ModelAsset] = []
        for case let url as URL in enumerator {
            guard try url.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true else { continue }
            let relative = url.resolvingSymlinksInPath().path.dropFirst(root.resolvingSymlinksInPath().path.count + 1)
            assets.append(try asset(url, name: "model/" + relative))
        }
        return assets.sorted { $0.name < $1.name }
    }

    private static func asset(_ url: URL, name: String) throws -> ModelAsset {
        let data = try Data(contentsOf: url)
        return ModelAsset(name: name, path: url.path,
            sha256: SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined(), bytes: Int64(data.count))
    }
}

@Test("an exported kgf-finders-v2 Core AI package routes every reference span within the routing rule; label gaps to the lab are reported",
      .enabled(if: FinderEngineLive.package != nil, "set MOOT_KGF_FINDERS_PACKAGE to an export's router/coreai/"))
func exportedFinderPackageRoutesWithinTheRoutingRule() async throws {
    let directory = try #require(FinderEngineLive.package)
    let package = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
    #expect(package.router.mode == .bins)
    let reference = try JSONDecoder().decode(FinderEngineLive.Reference.self,
        from: Data(contentsOf: directory.deletingLastPathComponent().appendingPathComponent("router_reference.json")))
    var passes = Array(repeating: [FactSelectorPass](), count: reference.spans.count)
    var finders: RuntimeFactFinders?
    for (index, member) in package.members.enumerated() {
        let memberDirectory = member.seed.directory
        let descriptor = try FinderEngineLive.descriptor(memberDirectory, member: member.variant.kind)
        try descriptor.validateIdentity()
        try descriptor.validateAssets()
        let backend: any ModelRuntimeBackend = member.variant.kind == .gliclass
            ? try await CoreAIRuntimeClassifierFactory(modelURL: memberDirectory.appendingPathComponent("selector.aimodel"),
                tokenizerURL: memberDirectory.appendingPathComponent("tokenizer.json")).load(descriptor: descriptor)
            : try await CoreAIArcticSelectorFactory(directory: memberDirectory).load(descriptor: descriptor)
        let current = try RuntimeFactFinders(package: package) { _, _, request in try await backend.classify(request) }
        for (spanIndex, span) in reference.spans.enumerated() {
            passes[spanIndex].append(try await current.findPass(index, spans: [span.text]))
        }
        if index == 0, let hold = ProcessInfo.processInfo.environment["MOOT_KGF_FINDERS_HOLD_SECONDS"].flatMap(Double.init),
           let first = reference.spans.first {
            print("finders-engine hold pid=\(ProcessInfo.processInfo.processIdentifier) seconds=\(hold)")
            let clock = ContinuousClock(), end = clock.now.advanced(by: .seconds(hold))
            var runs = 0
            while clock.now < end { _ = try await current.findPass(index, spans: [first.text]); runs += 1 }
            print("finders-engine hold done runs=\(runs)")
        }
        await backend.unload()
        finders = current
    }
    let router = try #require(finders)
    var tally = FinderEngineLive.Tally()
    for (spanIndex, span) in reference.spans.enumerated() {
        try FinderEngineLive.score(&tally, span: span,
            explanation: router.routeExplained(spans: [span.text], passes: passes[spanIndex]), finders: package.finders,
            mode: package.router.mode)
    }
    for (variant, worst) in tally.maxByVariant.sorted(by: { $0.key < $1.key }) {
        print("finders-engine label_gap \(variant) max_abs_dp \(String(format: "%.6f", worst.gap)) at \(worst.at) (reported, not gated)")
    }
    print("finders-engine labels compared \(tally.compared)")
    #expect(tally.compared > 0)
    print("finders-engine spans=\(reference.spans.count) send_set_differing=\(tally.setDiffering)"
        + " order_only=\(tally.orderOnly) differing_votes=\(tally.differingVotes) rule_failures=\(tally.ruleFailures)")
    #expect(tally.ruleFailures == 0)
}
#endif
