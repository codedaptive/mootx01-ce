// ModelsCommandTests+Fixtures.swift
//
// ModelsCommandTests' package fixtures: the extractor files and receipt, source trees and
// their tarball entries, the two-finder package, the stub judge package, and a manifest of defaults.

#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import CryptoKit
import Foundation
import ModelRuntimeKit
import MootInstallerCore
@testable import Mootx01TestSupport
import Testing
@testable import mootx01
import FactExtractionKit
import GeniusLocusKit
import MootFactExtractorActivation

extension ModelsCommandTests {
    static func receipt(_ weights: String) -> String {
        #"{"schema_version":1,"precision":"q4","weights_id":"\#(weights)","prefill_tokens":1024,"measured_peak_bytes":2291009624}"#
    }

    /// A Core AI extractor package's files (path, bytes).
    static func extractorFiles(receipt: String?) -> [(String, Data)] {
        var files = [("nuextract-tiny-q4.aimodel/main.mlirb", Data("placeholder".utf8)), ("tokenizer.json", Data("{}".utf8))]
        if let receipt { files.append(("export-receipt.json", Data(receipt.utf8))) }
        return files
    }

    static func sha(_ data: Data) -> String { SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined() }

    /// Write `files` under a fresh directory in `root`.
    static func source(_ files: [(String, Data)], in root: URL, name: String) throws -> URL {
        let directory = root.appendingPathComponent(name)
        for (path, data) in files {
            let url = directory.appendingPathComponent(path)
            try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            try data.write(to: url)
        }
        return directory
    }

    /// A tarball of the tree at `directory`, as a manifest entry pinning `pinned` (default: every file).
    static func entry(_ id: String, kind: ModelsManifest.Kind, tarballOf directory: URL, in root: URL,
                      pinned: ((String) -> Bool)? = nil) throws -> ModelsManifest.Entry {
        let tarball = root.appendingPathComponent("\(id)-\(UUID().uuidString).tar.gz")
        try Setup.tar(["-czf", tarball.path, "-C", directory.path, "."])
        let files = try InstalledModelPackage.regularFiles(under: directory).sorted().filter { pinned?($0) ?? true }.map { path in
            let data = try Data(contentsOf: directory.appendingPathComponent(path))
            return InstalledModelPackage.File(path: path, sha256: sha(data), bytes: Int64(data.count))
        }
        return ModelsManifest.Entry(id: id, kind: kind, shape: nil, runtime: "coreai", url: tarball,
            sha256: try ReleaseDownloader.sha256Hex(fileURL: tarball), weightsID: weights, files: files, isDefault: true)
    }

    static func finderFiles() throws -> ([(String, Data)], String) {
        let conformance = try FinderPackageFixture.conformanceTemplates()
        var files: [(String, Data)] = [], pins: [String: String] = [:], identity = ""
        for name in ["age.json", "event.json"] {
            let data = try Data(contentsOf: conformance.appendingPathComponent(name))
            files.append(("templates/\(name)", data)); pins[name] = sha(data); identity += "\(name)\t\(sha(data))\n"
        }
        let digest = sha(Data(identity.utf8))
        files.append(("selector_manifest.json", try JSONSerialization.data(withJSONObject: [
            "schema_version": 3, "architecture": "kgf-finders-v2", "template_sha256": digest,
            "template_files_sha256": pins, "template_identity_format": "filename-tab-sha256-newline-v1",
            "router_config_sha256": sha(FinderPackageFixture.routerConfig),
            "finders": [
                "factoid": ["labels": ["age"], "label_texts": ["age": "age: the stated age of a person in years"],
                            "variants": ["factoid_gliclass_plain": ["factoid_gliclass"]]],
                "fact": ["labels": ["event"], "label_texts": ["event": "event: a completed personal event or experience"],
                         "variants": ["fact_arctic_plain": ["fact_arctic"]]]]])))
        files.append(("router_config.json", FinderPackageFixture.routerConfig))
        files.append(("vocab.txt", Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\nage\n".utf8)))
        let members: [(String, [String: Any], (String, Data))] = [
            ("factoid_gliclass", ["schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "gliclass-coreai",
                                  "labels": ["age"], "max_labels": 1, "sequence_length": 1088, "temperature": 1.44,
                                  "class_token_pooling": "first"], ("tokenizer.json", try FinderPackageFixture.gliclassTokenizer())),
            ("fact_arctic", ["schema_version": 1, "architecture": "arctic-finder-member-v1",
                             "heads": ["categories": ["kind": "multilabel", "labels": ["event"]]],
                             "head_hidden_size": 8, "temperature": 0.75], ("vocab.txt", Data("{}".utf8)))]
        for (name, member, (tokenizer, tokenizerBytes)) in members {
            files.append(("\(name)/selector.aimodel/weights.bin", Data("placeholder".utf8)))
            files.append(("\(name)/\(tokenizer)", tokenizerBytes))
            files.append(("\(name)/member_manifest.json", try JSONSerialization.data(withJSONObject: member)))
            files.append(("\(name)/export-receipt.json", Data(#"{"schema_version":1,"measured_peak_bytes":300000000}"#.utf8)))
        }
        return (files, digest)
    }

    static func judgeFiles(templateSHA256: String) throws -> [(String, Data)] {
        let table = Data(#"{"default_confidence":0.4,"entries":[]}"#.utf8)
        return [("stub_judge_table.json", table), ("judge_manifest.json", try JSONSerialization.data(
            withJSONObject: ["schema_version": 2, "architecture": "stub-judge-v1", "prompt_format": "judge-prompt-v1",
                             "template_sha256": templateSHA256, "files_sha256": ["stub_judge_table.json": sha(table)],
                             "default_switch": "on"]))]
    }

    static func defaultsManifest(_ entries: [ModelsManifest.Entry]) throws -> ModelsManifest {
        try ModelsManifest(data: JSONSerialization.data(withJSONObject: ["schema_version": 1, "packages": entries.map { entry in
            ["id": entry.id, "kind": entry.kind.rawValue, "runtime": "coreai", "url": entry.url.absoluteString, "sha256": entry.sha256,
             "weights_id": entry.weightsID, "default": true,
             "files": entry.files.map { ["path": $0.path, "sha256": $0.sha256, "bytes": $0.bytes] as [String: Any] }] as [String: Any] }]))
    }
}
#endif
