#if os(macOS) && canImport(CoreAI)
import CryptoKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
@testable import GeniusLocusKit
import ModelRuntimeKit
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

/// Placeholder Tiny assets beside a selector package, for activation only,
/// and a placeholder product executable (`FactExtractorBuilder` looks for its
/// installed share beside that executable's install directory).
func tinyAssets(in root: URL) throws -> (asset: URL, executable: URL) {
    let tiny = root.appendingPathComponent("tiny-q4.aimodel")
    try FileManager.default.createDirectory(at: tiny, withIntermediateDirectories: true)
    try Data("placeholder".utf8).write(to: tiny.appendingPathComponent("weights.bin"))
    try Data(#"{"schema_version":1,"precision":"q4","prefill_tokens":1024,"measured_peak_bytes":1095761920}"#.utf8)
        .write(to: root.appendingPathComponent(NuExtractExportReceipt.fileName))
    let executable = root.appendingPathComponent("mootx01")
    try Data("placeholder".utf8).write(to: executable)
    return (tiny, executable)
}

/// A stub judge package over `templateSHA256`, its manifest's files pinned.
/// `defaults` are extra manifest fields (`default_switch`, `default_cut`).
func judgePackage(templateSHA256: String, schemaVersion: Int = FactJudgePackage.schemaVersion,
                  defaults: [String: Any] = [:]) throws -> URL {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent("judge-activation-\(UUID().uuidString)")
    do {
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let table = Data(#"{"default_confidence":0.4,"entries":[]}"#.utf8)
        try table.write(to: root.appendingPathComponent("stub_judge_table.json"))
        let manifest: [String: Any] = ["schema_version": schemaVersion, "architecture": "stub-judge-v1",
            "prompt_format": "judge-prompt-v1", "template_sha256": templateSHA256,
            "files_sha256": ["stub_judge_table.json": FinderPackageFixture.sha(table)]].merging(defaults) { $1 }
        try JSONSerialization.data(withJSONObject: manifest).write(to: root.appendingPathComponent("judge_manifest.json"))
        return root
    } catch {
        // The caller never receives the path on a throw, so this block deletes the directory.
        try? FileManager.default.removeItem(at: root)
        throw error
    }
}

/// Log lines gathered from the builder's `@Sendable` log closure.
final class LockedLines: @unchecked Sendable {
    private let lock = NSLock()
    private var lines: [String] = []
    func append(_ line: String) { lock.lock(); lines.append(line); lock.unlock() }
    var all: [String] { lock.lock(); defer { lock.unlock() }; return lines }
}
#endif
