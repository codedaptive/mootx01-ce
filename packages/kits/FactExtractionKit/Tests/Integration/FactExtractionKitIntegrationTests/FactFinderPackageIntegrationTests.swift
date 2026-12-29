import CryptoKit
import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitTestSupport
@testable import FactExtractionKitProviders
import ModelRuntimeKit

/// The `kgf-finders-v2` package tests that write real packages to a temporary
/// directory and load them: the `package` section of the shared
/// `kgf_finders_v2.json` vector (one case per package rule, run by both ports;
/// Rust: `rust-providers/tests/integration/fact_finder_package_integration.rs`),
/// the two-variant package, the vector's `pooling` section, and the router
/// over the seed record. The members run over stub runtimes, so no
/// model loads. The vector helpers are copies of the unit suite's
/// (`Tests/FactExtractionKitTests/FactFinderPackageConformanceTests.swift`):
/// a test target cannot share another's source.
@Suite struct FactFinderPackageIntegrationTests {
    /// `Tests/Conformance`, three path components up from this file.
    static let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().appendingPathComponent("Conformance")

    static func packageVector() throws -> [String: Any] {
        let url = conformance.appendingPathComponent("kgf_finders_v2.json")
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

    /// Edits that turn the vector's package into a two-variant one, shaped as
    /// p2's kgf-finders-winners-v1 export: the fact finder keeps only its
    /// GLiClass variant, the factoid finder only its Arctic variant (trusted
    /// for both its templates), so no template has an alternative. The router
    /// config drops the other variant from `variants`, `cut` and `curves`, and
    /// the manifest re-pins its SHA-256. Rust: `two_variant_edits`.
    static func twoVariantEdits() throws -> [[String: Any]] {
        let text = try #require(try packageVector()["router"] as? String)
        var router = try #require(try JSONSerialization.jsonObject(with: Data(text.utf8)) as? [String: Any])
        var groups = try #require(router["groups"] as? [String: [String: Any]])
        for (name, keep) in [("fact", "fact_gliclass_plain"), ("factoid", "factoid_arctic_plain")] {
            var group = try #require(groups[name])
            group["variants"] = try #require(group["variants"] as? [[String: Any]]).filter { $0["id"] as? String == keep }
            group["cut"] = try #require(group["cut"] as? [String: Any]).filter { $0.key == keep }
            var curves = try #require(group["curves"] as? [String: Any])
            curves["L_table"] = try #require(curves["L_table"] as? [String: Any]).filter { $0.key == keep }
            group["curves"] = curves
            group["trusted"] = try #require(group["trusted"] as? [String: String]).mapValues { _ in keep }
            groups[name] = group
        }
        router["groups"] = groups
        let routerData = try Self.json(router)
        let pin = SHA256.hash(data: routerData).map { String(format: "%02x", $0) }.joined()
        return [["target": "router", "value": String(decoding: routerData, as: UTF8.self)],
                ["target": "manifest", "path": ["router_config_sha256"], "value": pin],
                ["target": "manifest", "path": ["finders", "fact", "variants"], "value": ["fact_gliclass_plain": ["fact_gliclass_plain_s42"]]],
                ["target": "manifest", "path": ["finders", "factoid", "variants"], "value": ["factoid_arctic_plain": ["factoid_arctic_plain_s42"]]],
                ["target": "member_dir:fact_arctic_plain_s42"], ["target": "member_dir:factoid_gliclass_plain_s42"],
                ["target": "member_dir:factoid_gliclass_plain_s43"]]
    }
}
