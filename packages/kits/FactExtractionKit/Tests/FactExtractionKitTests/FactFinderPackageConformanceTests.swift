import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import ModelRuntimeKit

/// The `kgf-finders-v2` package and the finder router over it, from the shared
/// `kgf_finders_v2.json` vector (Rust:
/// `rust-providers/tests/fact_finder_package_conformance.rs`); the members
/// run over stub runtimes, so no model loads. The package-rule cases, the
/// two-variant package, the pooling vector and the router over the seed
/// record are in the integration group (`FactFinderPackageIntegrationTests`,
/// `Tests/Integration/FactExtractionKitIntegrationTests/FactFinderPackageIntegrationTests+*.swift`).
@Suite struct FactFinderPackageConformanceTests {
    static func packageVector() throws -> [String: Any] {
        let url = TemplateProjectionConformanceTests.conformance.appendingPathComponent("kgf_finders_v2.json")
        let root = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
        return try #require(root["package"] as? [String: Any])
    }

    /// Sets (or deletes) the value at `path` inside `object`.
    static func edit(_ object: inout [String: Any], path: ArraySlice<String>, value: Any?) {
        guard let key = path.first else { return }
        if path.count == 1 { object[key] = value; return }
        var child = object[key] as? [String: Any] ?? [:]
        edit(&child, path: path.dropFirst(), value: value)
        object[key] = child
    }

    /// `object` as JSON, written by hand because `JSONSerialization` writes an
    /// integral `Double` such as 2.0 as `2`: here a floating-point number keeps
    /// Swift's round-trip description (`2.0`, `0.4375`), so the vector's
    /// integral-float case reaches the decoder as written. Keys are sorted.
    static func json(_ object: Any) throws -> Data {
        func write(_ value: Any) throws -> String {
            switch value {
            case is NSNull:
                return "null"
            case let dictionary as [String: Any]:
                return "{" + (try dictionary.keys.sorted().map { try write($0) + ":" + write(dictionary[$0]!) }).joined(separator: ",") + "}"
            case let array as [Any]:
                return "[" + (try array.map(write)).joined(separator: ",") + "]"
            case let string as String:
                return String(decoding: try JSONSerialization.data(withJSONObject: string, options: .fragmentsAllowed), as: UTF8.self)
            case let number as NSNumber:
                if CFGetTypeID(number) == CFBooleanGetTypeID() { return number.boolValue ? "true" : "false" }
                return CFNumberIsFloatType(number) ? "\(number.doubleValue)" : "\(number.int64Value)"
            default:
                throw FactExtractionError.invalidRequest("unexpected JSON value in the fixture")
            }
        }
        return Data(try write(object).utf8)
    }

    /// Writes the vector's package, with `edits` applied, for `runtime`.
    static func package(edits: [[String: Any]] = [], runtime: String = "gliclass-coreai") throws -> URL {
        let vector = try packageVector()
        var templates = try #require(vector["templates"] as? [String: String])
        var manifest = try #require(vector["manifest"] as? [String: Any])
        var members = try #require(vector["members"] as? [String: [String: Any]])
        var router: String? = try #require(vector["router"] as? String)
        var manifestText: String?, levelMap: String?
        for (name, _) in members { members[name]!["runtime"] = members[name]!["runtime"].map { _ in runtime } }
        var removed = Set<String>(), memberFiles: [String: String] = [:]
        let gliclassFiles = try #require(vector["gliclass_member_files"] as? [String: String])
        for (name, member) in members where member["architecture"] as? String == "gliclass-finder-member-v1" {
            for (file, text) in gliclassFiles { memberFiles["\(name)/\(file)"] = text }
        }
        for edit in edits {
            let target = try #require(edit["target"] as? String)
            let path = ArraySlice(edit["path"] as? [String] ?? [])
            let value: Any? = edit["delete"] as? Bool == true ? nil : edit["value"]
            if target == "manifest" { Self.edit(&manifest, path: path, value: value) }
            else if target.hasPrefix("member:") { Self.edit(&members[String(target.dropFirst(7))]!, path: path, value: value) }
            else if target.hasPrefix("member_dir:") { removed.insert(String(target.dropFirst(11))) }
            else if target.hasPrefix("gliclass_member_file:") { memberFiles[String(target.dropFirst(21))] = value as? String }
            else if target.hasPrefix("template:") { templates[String(target.dropFirst(9))] = value as? String }
            else if target == "router" { router = value as? String }
            else if target == "manifest_text" { manifestText = value as? String }
            else if target == "level_map" { levelMap = value as? String }
        }
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("kgf-finders-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root.appendingPathComponent("templates"), withIntermediateDirectories: true)
        for (name, text) in templates { try Data(text.utf8).write(to: root.appendingPathComponent("templates/\(name)")) }
        try Data(try #require(vector["vocab"] as? String).utf8).write(to: root.appendingPathComponent("vocab.txt"))
        try (manifestText.map { Data($0.utf8) } ?? Self.json(manifest)).write(to: root.appendingPathComponent("selector_manifest.json"))
        if let router { try Data(router.utf8).write(to: root.appendingPathComponent("router_config.json")) }
        if let levelMap { try Data(levelMap.utf8).write(to: root.appendingPathComponent(FactFinderPackage.levelMapFileName)) }
        for (name, member) in members where !removed.contains(name) {
            try FileManager.default.createDirectory(at: root.appendingPathComponent(name), withIntermediateDirectories: true)
            try Self.json(member).write(to: root.appendingPathComponent("\(name)/member_manifest.json"))
        }
        for (path, text) in memberFiles where !removed.contains(String(path.prefix { $0 != "/" })) {
            try Data(text.utf8).write(to: root.appendingPathComponent(path))
        }
        return root
    }

    /// Answers each member request from fixed probabilities per span and
    /// records it: `values[member][span text][template]`.
    actor StubMembers {
        var requests: [(member: String, kind: FactFinderMember, request: ClassificationRequest)] = []
        let values: [String: [String: [String: Double]]]
        init(_ values: [String: [String: [String: Double]]]) { self.values = values }
        func classify(_ member: String, _ kind: FactFinderMember, _ request: ClassificationRequest) throws -> RuntimeClassification {
            requests.append((member, kind, request))
            let table = values[member]![request.text]!
            let scores = request.labels.map { label in
                RuntimeScore(labelID: label.id, value: table[kind == .arctic ? String(label.id.dropFirst("categories/".count)) : label.id]!)
            }
            return RuntimeClassification(requestID: request.requestID, scores: scores, coveredLabels: scores.count, truncated: false)
        }
    }

    @Test("a pinned level map routes a kind by its rule at the estate's level, falls back looser, and is not applied in curves mode")
    func theLevelMapRoutesARecord() async throws {
        let cases = try #require(try Self.packageVector()["cases"] as? [[String: Any]])
        let edits = try #require(cases.first { $0["name"] as? String == "level_map_pinned" }?["edits"] as? [[String: Any]])
        let directory = try Self.package(edits: edits)
        defer { try? FileManager.default.removeItem(at: directory) }
        // The record of `FactFinderPackageIntegrationTests.theRouterRoutesARecord`. age's rule: strong factoid_arctic_plain at tA 140, bA 100, weak
        // factoid_gliclass_plain at tB 130. Arctic's 0.875 on span 0 (byte 159) passes alone; the GLiClass mean 0.5
        // (byte 128) is under its tB: bin 2 on Arctic's best span, with Arctic's probability.
        let a = "x <<EOF age", b = "age two"
        let values: [String: [String: [String: Double]]] = [
            "fact_gliclass_plain_s42": ["x < <EOF age": ["event": 0.25, "purchase": 0.0], b: ["event": 0.125, "purchase": 0.0]],
            "fact_arctic_plain_s42": [a: ["event": 0.0, "purchase": 0.25], b: ["event": 0.9375, "purchase": 0.25]],
            "factoid_gliclass_plain_s42": ["x < <EOF age": ["age": 0.25, "birthday": 0.75], b: ["age": 0.75, "birthday": 0.75]],
            "factoid_gliclass_plain_s43": ["x < <EOF age": ["age": 0.25, "birthday": 0.75], b: ["age": 0.25, "birthday": 0.75]],
            "factoid_arctic_plain_s42": [a: ["age": 0.875, "birthday": 0.0], b: ["age": 0.0, "birthday": 0.0]],
        ]
        func route(_ package: FactFinderPackage) async throws -> [FactRoutedFinding] {
            let stub = StubMembers(values)
            return try await RuntimeFactFinders(package: package) { try await stub.classify($0, $1, $2) }.find(spans: [a, b])
        }
        let event = FactRoutedFinding(span: 0, finding: FactTemplateFinding(template: "event", confidence: 0.25))
        let birthday = FactRoutedFinding(span: 0, finding: FactTemplateFinding(template: "birthday", confidence: 0.75))
        let package = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        #expect(try await route(package) == [event, FactRoutedFinding(span: 0, finding: FactTemplateFinding(template: "age", confidence: 0.875)), birthday])
        #expect(package.qualityLevelIdentity.isEmpty)
        // Asking 95 falls back to 90: the same rule, reported, and the identity does not move.
        let strict = try package.applyingQualityLevels(["age": 95])
        #expect(strict.qualityLevelReport == "fallback age 95 -> 90, birthday 90 -> bins cut, event 90 -> bins cut, purchase 90 -> bins cut")
        #expect(strict.qualityLevelIdentity.isEmpty)
        // 75 has no rule and nothing looser does: the bins cut, as with no map (bin 1 on the trusted span 1).
        let loose = try package.applyingQualityLevels(["age": 75])
        #expect(try await route(loose) == [event, FactRoutedFinding(span: 1, finding: FactTemplateFinding(template: "age", confidence: 0.5)), birthday])
        #expect(loose.qualityLevelReport.hasPrefix("fallback age 75 -> bins cut, "))
        #expect(loose.qualityLevelIdentity == "age=bins")
        // Back to the default from a non-default package.
        #expect(try loose.applyingQualityLevels([:]).finders[1].router == package.finders[1].router)
        // Curves mode reads no level rule.
        let curves = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai", thresholdMode: .curves)
            .applyingQualityLevels(["age": 80])
        #expect(curves.qualityLevelReport == "not applied (curves mode)")
        #expect(curves.qualityLevelIdentity.isEmpty)
        #expect(curves.finders[1].router.levelRules.isEmpty && curves.finders[1].router.trusted["age"] == "factoid_gliclass_plain")
    }

    @Test("a member's incomplete output or reserved marker is refused")
    func memberFailures() async throws {
        let directory = try Self.package()
        defer { try? FileManager.default.removeItem(at: directory) }
        let package = try FactFinderPackage(directory: directory, runtime: "gliclass-coreai")
        let marker = try RuntimeFactFinders(package: package) { _, _, _ in throw RuntimeFailure.reservedMarker }
        await #expect(throws: FactExtractionError.invalidRequest("selector span holds a reserved GLiClass marker")) {
            try await marker.find(spans: ["a [SEP] b"])
        }
        let short = try RuntimeFactFinders(package: package) { _, _, request in
            RuntimeClassification(requestID: request.requestID, scores: [], coveredLabels: 0, truncated: false)
        }
        await #expect(throws: FactExtractionError.inferenceFailed("incomplete finder output")) { try await short.find(spans: ["age"]) }
        let oversized = try RuntimeFactFinders(package: package) { _, _, _ in throw RuntimeFailure.requestLimitExceeded }
        await #expect(throws: FactExtractionError.needsSubdivision("finder member input exceeds its largest sequence length")) {
            try await oversized.find(spans: ["age"])
        }
        let denied = try RuntimeFactFinders(package: package) { _, _, _ in throw RuntimeFailure.resourceDenied }
        await #expect(throws: FactExtractionError.unavailable("finder member: resourceDenied")) {
            try await denied.find(spans: ["age"])
        }
        let failing = try RuntimeFactFinders(package: package) { _, _, _ in throw RuntimeFailure.assetMismatch }
        do { _ = try await failing.find(spans: ["age"]); Issue.record("a failing member was accepted") }
        catch FactExtractionError.unavailable(let reason) { #expect(reason == "finder member: assetMismatch") }
    }

    @Test("a GLiClass member refuses non-string pooling values",
        arguments: ["null", "7", "true", #"{"first":null}"#, #"{"average":null}"#, "{}"])
    func nonStringPoolingIsRefused(_ value: String) throws {
        let directory = try Self.package()
        defer { try? FileManager.default.removeItem(at: directory) }
        let member = directory.appendingPathComponent("factoid_gliclass_plain_s42")
        let url = member.appendingPathComponent(GliclassMemberManifest.fileName)
        var manifest = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
        manifest["class_token_pooling"] = try JSONSerialization.jsonObject(with: Data(value.utf8), options: .fragmentsAllowed)
        try JSONSerialization.data(withJSONObject: manifest).write(to: url)
        #expect(throws: FactExtractionError.invalidRequest("invalid GLiClass finder member")) {
            try GliclassMemberManifest(directory: member, runtime: "gliclass-coreai")
        }
    }

    @Test("a GLiClass member manifest sets the runtime shape")
    func memberManifestSetsTheShape() throws {
        let directory = try Self.package()
        defer { try? FileManager.default.removeItem(at: directory) }
        let manifest = directory.appendingPathComponent("factoid_gliclass_plain_s42/member_manifest.json")
        let descriptor = ModelPackageDescriptor(packageID: "p", checkpointRevision: "r",
            assets: [ModelAsset(name: "member_manifest.json", path: manifest.path, sha256: String(repeating: "0", count: 64), bytes: 1)],
            tokenizerHash: "", architecture: "gliclass-coreai", precision: "fp32", backendABI: "coreai-gliclass-v1",
            adapterVersion: "1", supportedTaskKinds: ["classification"], languages: ["en"], inputLimit: 65_536,
            outputLimit: 0, installedBytes: 1, estimatedPeakBytes: 1)
        #expect(try GliclassRuntimeShape.forPackage(descriptor, runtime: "gliclass-coreai")
            == .init(labelCapacity: 2, sequenceLength: 1088, temperature: 1.25, classTokenPooling: .first))
        #expect(throws: RuntimeFailure.unsupportedPackage) { try GliclassRuntimeShape.forPackage(descriptor, runtime: "gliclass-candle") }
    }

    /// `installedLibrary` loads the library the package's selector uses: the
    /// finder package's verified library, an Arctic package's `templates/`
    /// under its `template_sha256`; a v1 GLiClass package and a v1 finder
    /// package are refused by name, an unknown architecture refused. `mootx01 upgrade` re-projects stored
    /// facts against it.
    @Test("the installed library follows the package's selector")
    func installedLibraryFollowsThePackagesSelector() throws {
        let finders = try Self.package()
        defer { try? FileManager.default.removeItem(at: finders) }
        let library = try SelectorTemplatePackage.installedLibrary(directory: finders)
        #expect(library.templates.keys.sorted() == ["age", "birthday", "event", "purchase"])
        let arctic = try arcticPackage(conformance: TemplateProjectionConformanceTests.conformance, extra: [:])
        defer { try? FileManager.default.removeItem(at: arctic) }
        let arcticLibrary = try SelectorTemplatePackage.installedLibrary(directory: arctic)
        #expect(arcticLibrary.templates.keys.sorted() == ["age"])
        #expect(arcticLibrary.digest == (try ArcticSelectorManifest(directory: arctic)).templateSHA256)
        // Template bytes that no longer match the manifest's identity are refused.
        let age = arctic.appendingPathComponent("templates/age.json")
        let original = try Data(contentsOf: age)
        try (original + Data(" ".utf8)).write(to: age)
        #expect(throws: FactExtractionError.self) { try SelectorTemplatePackage.installedLibrary(directory: arctic) }
        try original.write(to: age)
        try JSONSerialization.data(withJSONObject: ["architecture": "gliclass-template-selector-v1", "schema_version": 1])
            .write(to: arctic.appendingPathComponent("selector_manifest.json"))
        #expect(throws: FactExtractionError.invalidRequest(SelectorTemplatePackage.gliclassV1Refusal)) {
            try SelectorTemplatePackage.installedLibrary(directory: arctic)
        }
        try JSONSerialization.data(withJSONObject: ["architecture": "kgf-finders-v1", "schema_version": 2])
            .write(to: arctic.appendingPathComponent("selector_manifest.json"))
        #expect(throws: FactExtractionError.invalidRequest(SelectorTemplatePackage.findersV1Refusal)) {
            try SelectorTemplatePackage.installedLibrary(directory: arctic)
        }
        try JSONSerialization.data(withJSONObject: ["architecture": "unknown-selector"])
            .write(to: arctic.appendingPathComponent("selector_manifest.json"))
        #expect(throws: FactExtractionError.invalidRequest("unsupported selector architecture")) {
            try SelectorTemplatePackage.installedLibrary(directory: arctic)
        }
    }
}
