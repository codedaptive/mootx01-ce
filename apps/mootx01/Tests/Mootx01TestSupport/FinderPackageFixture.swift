import CryptoKit
import Foundation

/// A two-template `kgf-finders-v2` package with placeholder model bytes, for
/// activation tests: the factoid finder over `age` with one GLiClass variant
/// (seed member `factoid_gliclass`), the fact finder over `event` with one
/// Arctic variant (seed member `fact_arctic`), and a router config over them.
/// The templates are the v4 ones FactExtractionKit's conformance vectors share.
/// `make(levelMap: true)` adds a second factoid variant (Arctic, seed member
/// `factoid_arctic`) and a pinned `level-map.json` (`levelMap`) over `age`.
enum FinderPackageFixture {
    static func sha(_ data: Data) -> String { SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined() }

    /// FactExtractionKit's v4 conformance templates, found above the running test products:
    /// this file is in a library target, whose `#filePath` names no real directory under `make`.
    static func conformanceTemplates() throws -> URL {
        let relative = "packages/kits/FactExtractionKit/Tests/Conformance/template_projection_v2_templates"
        guard let root = firstTestProductAncestor(where: {
            FileManager.default.fileExists(atPath: $0.appendingPathComponent(relative).path)
        }) else { throw CocoaError(.fileNoSuchFile, userInfo: [NSFilePathErrorKey: relative]) }
        return root.appendingPathComponent(relative)
    }

    static func gliclassTokenizer() throws -> Data {
        try Data(contentsOf: conformanceTemplates().deletingLastPathComponent().appendingPathComponent("gliclass_tokenizer_v1.json"))
    }

    /// The fixture's `router_config.json`: one variant per finder, every cut
    /// byte 128 and an L table rising by one per byte.
    static let routerConfig: Data = {
        func group(_ variant: String, _ model: String, _ template: String) -> [String: Any] {
            ["variants": [["id": variant, "model": model]], "templates": [template], "trusted": [template: variant],
             "cut": [variant: [template: ["byte": 128]]],
             "curves": ["K": 330, "KF": 330, "L_table": [variant: [template: Array(0..<256)]]]]
        }
        let config: [String: Any] = ["schema_version": 1, "threshold_mode": "bins", "ceiling": 10, "groups": [
            "factoid": group("factoid_gliclass_plain", "gliclass", "age"), "fact": group("fact_arctic_plain", "arctic", "event")]]
        return try! JSONSerialization.data(withJSONObject: config, options: [.sortedKeys])
    }()

    /// Every fixture member's measured-peak receipt: the charge the
    /// activation reads (`ProcessModelRuntime.memberDescriptor`).
    static let memberPeakBytes: Int64 = 300_000_000
    static let memberReceipt = #"{"schema_version":1,"measured_peak_bytes":300000000}"#

    /// The leveled package's router config: the fixture's, with `age` also
    /// scored by `factoid_arctic_plain` (cut byte 128).
    static let leveledRouterConfig: Data = {
        var config = try! JSONSerialization.jsonObject(with: routerConfig) as! [String: Any]
        var groups = config["groups"] as! [String: [String: Any]]
        var factoid = groups["factoid"]!
        factoid["variants"] = [["id": "factoid_gliclass_plain", "model": "gliclass"], ["id": "factoid_arctic_plain", "model": "arctic"]]
        factoid["cut"] = ["factoid_gliclass_plain": ["age": ["byte": 128]], "factoid_arctic_plain": ["age": ["byte": 128]]]
        factoid["curves"] = ["K": 330, "KF": 330, "L_table": ["factoid_gliclass_plain": ["age": Array(0..<256)],
                                                              "factoid_arctic_plain": ["age": Array(0..<256)]]]
        groups["factoid"] = factoid
        config["groups"] = groups
        return try! JSONSerialization.data(withJSONObject: config, options: [.sortedKeys])
    }()

    /// The leveled package's `level-map.json`: `age` at 90 is its bins cut
    /// (the GLiClass variant at 128, the Arctic one weak at 128, no band); at
    /// 80 the Arctic variant is strong at 120 with a band from 100.
    static let levelMap = Data(#"""
        {"schema_version":1,"kinds":{"age":{"90":{"strong":"factoid_gliclass_plain","tA":128,"bA":0,"tB":{"factoid_arctic_plain":128}},"80":{"strong":"factoid_arctic_plain","tA":120,"bA":100,"tB":{"factoid_gliclass_plain":128}}}}}
        """#.utf8)

    /// Writes the package under a fresh temporary directory and returns it.
    static func make(levelMap leveled: Bool = false) throws -> URL {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("finders-activation-\(UUID().uuidString)")
        do {
            try populate(root, leveled: leveled)
            return root
        } catch {
            // A failed write must not leave a half-written package in the temporary directory.
            try? FileManager.default.removeItem(at: root)
            throw error
        }
    }

    private static func populate(_ root: URL, leveled: Bool) throws {
        let templates = root.appendingPathComponent("templates")
        try FileManager.default.createDirectory(at: templates, withIntermediateDirectories: true)
        let conformance = try FinderPackageFixture.conformanceTemplates()
        var files: [String: String] = [:], identity = ""
        for name in ["age.json", "event.json"] {
            let data = try Data(contentsOf: conformance.appendingPathComponent(name))
            try data.write(to: templates.appendingPathComponent(name))
            files[name] = sha(data)
            identity += name + "\t" + sha(data) + "\n"
        }
        let router = leveled ? leveledRouterConfig : routerConfig
        let factoidVariants: [String: [String]] = leveled
            ? ["factoid_gliclass_plain": ["factoid_gliclass"], "factoid_arctic_plain": ["factoid_arctic"]]
            : ["factoid_gliclass_plain": ["factoid_gliclass"]]
        var manifest: [String: Any] = [
            "schema_version": 3, "architecture": "kgf-finders-v2", "template_sha256": sha(Data(identity.utf8)),
            "template_files_sha256": files, "template_identity_format": "filename-tab-sha256-newline-v1",
            "router_config_sha256": sha(router),
            "finders": [
                "factoid": ["labels": ["age"], "label_texts": ["age": "age: the stated age of a person in years"],
                            "variants": factoidVariants],
                "fact": ["labels": ["event"], "label_texts": ["event": "event: a completed personal event or experience"],
                         "variants": ["fact_arctic_plain": ["fact_arctic"]]]]]
        if leveled {
            manifest["level_map_sha256"] = sha(levelMap)
            try levelMap.write(to: root.appendingPathComponent("level-map.json"))
        }
        try JSONSerialization.data(withJSONObject: manifest).write(to: root.appendingPathComponent("selector_manifest.json"))
        try router.write(to: root.appendingPathComponent("router_config.json"))
        try Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\nage\n".utf8).write(to: root.appendingPathComponent("vocab.txt"))
        var members: [(String, [String: Any], (String, Data))] = [
            ("factoid_gliclass", ["schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "gliclass-coreai",
                                  "labels": ["age"], "max_labels": 1, "sequence_length": 1088, "temperature": 1.44,
                                  "class_token_pooling": "first"], ("tokenizer.json", try gliclassTokenizer())),
            ("fact_arctic", ["schema_version": 1, "architecture": "arctic-finder-member-v1",
                             "heads": ["categories": ["kind": "multilabel", "labels": ["event"]]],
                             "head_hidden_size": 8, "temperature": 0.75], ("vocab.txt", Data("{}".utf8)))]
        if leveled {
            members.append(("factoid_arctic", ["schema_version": 1, "architecture": "arctic-finder-member-v1",
                                               "heads": ["categories": ["kind": "multilabel", "labels": ["age"]]],
                                               "head_hidden_size": 8, "temperature": 0.75], ("vocab.txt", Data("{}".utf8))))
        }
        for (name, member, (tokenizer, tokenizerBytes)) in members {
            let directory = root.appendingPathComponent(name)
            try FileManager.default.createDirectory(at: directory.appendingPathComponent("selector.aimodel"), withIntermediateDirectories: true)
            try Data("placeholder".utf8).write(to: directory.appendingPathComponent("selector.aimodel/weights.bin"))
            try tokenizerBytes.write(to: directory.appendingPathComponent(tokenizer))
            try JSONSerialization.data(withJSONObject: member).write(to: directory.appendingPathComponent("member_manifest.json"))
            try Data(memberReceipt.utf8).write(to: directory.appendingPathComponent("export-receipt.json"))
        }
        try Data("{}".utf8).write(to: root.appendingPathComponent("tokenizer.json"))
    }
}
