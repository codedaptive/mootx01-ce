#if os(macOS) && canImport(CoreAI)
import CryptoKit
import FactExtractionKit
import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import Testing

enum GliclassExportParity {
    static let environmentKey = "MOOT_GLICLASS_FINDER_MEMBER"
    static let tolerance = 0.01

    /// The member directory the variable names. Only an unset variable skips
    /// the test; a set variable naming a directory without a valid member
    /// fails it when the package files are read.
    static var member: URL? {
        guard let path = ProcessInfo.processInfo.environment[environmentKey], !path.isEmpty else { return nil }
        return URL(fileURLWithPath: path, isDirectory: true)
    }

    struct Reference: Decodable {
        struct Span: Decodable {
            let rowID: String
            let spanIndex: Int
            let text: String
            let inputIDs: [Int32]
            let probabilities: [Double]
            enum CodingKeys: String, CodingKey {
                case rowID = "row_id", spanIndex = "span_index", text, inputIDs = "input_ids", probabilities
            }
        }
        let labels: [String]
        let temperature: Double
        let length: Int
        let spans: [Span]
    }

    static func reference(for member: URL) throws -> Reference {
        let local = member.appendingPathComponent("reference.json")
        let url = FileManager.default.fileExists(atPath: local.path) ? local
            : member.deletingLastPathComponent().appendingPathComponent("reference.json")
        return try JSONDecoder().decode(Reference.self, from: Data(contentsOf: url))
    }

    /// The `gliclass-coreai` descriptor over every file the member holds, as
    /// the product's `ProcessModelRuntime.gliclassMemberDescriptor` lists them
    /// (that builder lives in the app target, out of this package's reach).
    static func descriptor(_ directory: URL) throws -> ModelPackageDescriptor {
        var assets = try files(in: directory.appendingPathComponent("selector.aimodel"), prefix: "model/")
        for name in ["tokenizer.json", GliclassMemberManifest.fileName] {
            assets.append(try asset(directory.appendingPathComponent(name), name: name))
        }
        let installed = assets.reduce(Int64(0)) { $0 + $1.bytes }
        let draft = ModelPackageDescriptor(packageID: "", checkpointRevision: assets.first { $0.name == GliclassMemberManifest.fileName }!.sha256,
            assets: assets, tokenizerHash: assets.first { $0.name == "tokenizer.json" }!.sha256,
            architecture: "gliclass-coreai", precision: "fp16", backendABI: "coreai-gliclass-v1",
            adapterVersion: "kgf-finders-selected-tiny-v2", supportedTaskKinds: ["classification"], languages: ["en"],
            inputLimit: 64 * 1024, outputLimit: 0, installedBytes: installed,
            estimatedPeakBytes: installed * 3 + 268_435_456)
        return ModelPackageDescriptor(packageID: try draft.derivedPackageID(),
            checkpointRevision: draft.checkpointRevision, assets: draft.assets, tokenizerHash: draft.tokenizerHash,
            architecture: draft.architecture, precision: draft.precision, backendABI: draft.backendABI,
            adapterVersion: draft.adapterVersion, supportedTaskKinds: draft.supportedTaskKinds,
            languages: draft.languages, inputLimit: draft.inputLimit, outputLimit: draft.outputLimit,
            installedBytes: draft.installedBytes, estimatedPeakBytes: draft.estimatedPeakBytes)
    }

    private static func files(in root: URL, prefix: String) throws -> [ModelAsset] {
        guard let enumerator = FileManager.default.enumerator(at: root, includingPropertiesForKeys: [.isRegularFileKey])
        else { throw RuntimeFailure.assetMismatch }
        var assets: [ModelAsset] = []
        for case let url as URL in enumerator {
            guard try url.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true else { continue }
            let relative = url.resolvingSymlinksInPath().path
                .dropFirst(root.resolvingSymlinksInPath().path.count + 1)
            assets.append(try asset(url, name: prefix + relative))
        }
        return assets.sorted { $0.name < $1.name }
    }

    private static func asset(_ url: URL, name: String) throws -> ModelAsset {
        let data = try Data(contentsOf: url)
        return ModelAsset(name: name, path: url.path,
            sha256: SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined(), bytes: Int64(data.count))
    }
}

@Test("an exported gliclass-coreai finder member is gated at 0.01 unless its receipt or router export reads within_bar false",
      .enabled(if: GliclassExportParity.member != nil, "set MOOT_GLICLASS_FINDER_MEMBER to a GLiClass member of the export's coreai/"))
func exportedGliclassFinderMemberFollowsReceiptOrRouterExport() async throws {
    let directory = try #require(GliclassExportParity.member)
    let parity = try ReceiptParity(member: directory, bar: GliclassExportParity.tolerance)
    let reference = try GliclassExportParity.reference(for: directory)
    let package = try FactFinderPackage(directory: directory.deletingLastPathComponent(), runtime: "gliclass-coreai")
    let member = try #require(package.members.first { $0.seed.directory.standardizedFileURL == directory.standardizedFileURL })
    let finder = member.finder
    let manifest = try #require(member.seed.gliclass)
    #expect(reference.labels == manifest.labels)
    #expect(reference.temperature == manifest.temperature)
    #expect(reference.length == manifest.sequenceLength)

    let descriptor = try GliclassExportParity.descriptor(directory)
    try descriptor.validateIdentity()
    try descriptor.validateAssets()
    let tokenizerURL = directory.appendingPathComponent("tokenizer.json")
    let backend = try await CoreAIRuntimeClassifierFactory(
        modelURL: directory.appendingPathComponent("selector.aimodel"), tokenizerURL: tokenizerURL)
        .load(descriptor: descriptor)
    let encoder = try GliclassPromptEncoder(tokenizerURL: tokenizerURL)
    let labelTexts = finder.gliclassLabels.map(\.text)

    var worst = (difference: 0.0, span: "", label: "")
    var longest = 0, idMismatches: [String] = [], overTolerance: [String] = []
    for span in reference.spans {
        let name = "\(span.rowID)#\(span.spanIndex)"
        let ids = encoder.ids(labels: labelTexts, text: RuntimeFactFinders.rewrite(span.text))
        let windows = try GliclassPrompt.windows(ids: ids,
            specialMask: [true] + Array(repeating: false, count: ids.count - 2) + [true],
            limit: manifest.sequenceLength, separator: encoder.tokens.separator).count
        longest = max(longest, ids.count)
        if ids != span.inputIDs {
            let first = (0..<min(ids.count, span.inputIDs.count)).first { ids[$0] != span.inputIDs[$0] }
                ?? min(ids.count, span.inputIDs.count)
            idMismatches.append("\(name): product \(ids.count) ids, lab \(span.inputIDs.count), first difference at \(first)")
        }
        let response = try await backend.classify(ClassificationRequest(requestID: UUID(), text: RuntimeFactFinders.rewrite(span.text),
            labels: finder.gliclassLabels, multiLabel: true, taskRecipe: FactFinderPackage.architectureName,
            limit: finder.labels.count, deadline: Date().addingTimeInterval(60)))
        let scores = Dictionary(uniqueKeysWithValues: response.scores.map { ($0.labelID, $0.value) })
        var spanWorst = (difference: 0.0, label: "")
        for (label, expected) in zip(manifest.labels, span.probabilities) {
            let observed = try #require(scores[label])
            let difference = abs(observed - expected)
            if difference > spanWorst.difference { spanWorst = (difference, label) }
            if difference > GliclassExportParity.tolerance {
                overTolerance.append("\(name)/\(label): product \(observed), lab \(expected)")
            }
        }
        if spanWorst.difference > worst.difference { worst = (spanWorst.difference, name, spanWorst.label) }
        print("gliclass-parity coreai span=\(name) tokens=\(ids.count) windows=\(windows) max_abs_diff=\(spanWorst.difference) label=\(spanWorst.label)")
    }
    await backend.unload()
    let decision = ParityDecision.of(withinBar: parity.withinBar, gap: worst.difference, bar: GliclassExportParity.tolerance)
    print("gliclass-parity coreai spans=\(reference.spans.count) labels=\(manifest.labels.count) max_abs_diff=\(worst.difference) worst_span=\(worst.span) worst_label=\(worst.label) longest_prompt_tokens=\(longest) id_mismatches=\(idMismatches.count) over_tolerance=\(overTolerance.count) within_tolerance=\(worst.difference <= GliclassExportParity.tolerance) \(parity.report) parity=\(decision)")
    print("gliclass-parity coreai over_tolerance_entries=\(overTolerance)")
    #expect(idMismatches.isEmpty, "\(idMismatches)")
    #expect(decision != .overBar, "\(overTolerance)")
}
#endif
