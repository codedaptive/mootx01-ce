#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit
import Testing
@testable import mootx01

extension ModelsCommandTests {
    @Test("An already installed judge needs an installed selector before its key is written",
          arguments: ["none", "missing", "present"])
    func alreadyInstalledJudgeNeedsItsSelector(selectorCase: String) async throws {
        let fm = FileManager.default
        let settings = fm.temporaryDirectory.appendingPathComponent("judge-selector-\(UUID().uuidString)", isDirectory: true)
        defer { try? fm.removeItem(at: settings) }
        let config = settings.appendingPathComponent("config.json")
        let package = settings.appendingPathComponent("models/judge-a", isDirectory: true)
        let selector = settings.appendingPathComponent("models/finder-a", isDirectory: true)
        try fm.createDirectory(at: package, withIntermediateDirectories: true)
        try Data("x".utf8).write(to: package.appendingPathComponent("a"))
        let archive = String(repeating: "1", count: 64)
        let files = [InstalledModelPackage.File(path: "a",
            sha256: "2d711642b726b04401627ca9fbac32f5c8530fb1903cc4db02258717921a4881", bytes: 1)]
        try InstalledModelPackage(id: "judge-a", kind: "judge", runtime: "coreai", archiveSHA256: archive,
                                  weightsID: Self.weights, files: files).encoded()
            .write(to: package.appendingPathComponent(InstalledModelPackage.fileName))
        if selectorCase != "none" {
            try JSONSerialization.data(withJSONObject: ["fact_extraction": ["selector_package": selector.path]]).write(to: config)
        }
        if selectorCase == "present" { try fm.createDirectory(at: selector, withIntermediateDirectories: true) }
        let installer = ModelPackageInstaller(settingsDirectory: settings, runtime: "coreai",
            validate: { _, _, _ in nil }, keys: { kind, directory in ["\(kind)_package": directory.path] },
            fetch: { _, _, _ in throw ModelInstallError("no fetch") }, clearCompiledCache: { _ in })
        let entry = ModelsManifest.Entry(id: "judge-a", kind: .judge, shape: nil, runtime: "coreai",
            url: URL(string: "https://example.test/judge-a.tar.gz")!, sha256: archive, weightsID: Self.weights,
            files: files, isDefault: true)

        let outcome = await installer.install(entry)

        let root = (try? Data(contentsOf: config)).flatMap { try? JSONSerialization.jsonObject(with: $0) as? [String: Any] }
        let judgeKey = (root?["fact_extraction"] as? [String: Any])?["judge_package"] as? String
        if selectorCase == "present" {
            #expect(outcome == .unchanged(id: "judge-a"))
            #expect(judgeKey == package.path)
        } else {
            #expect(outcome == .refused(id: "judge-a", reason: "a judge package needs the finder package installed first"))
            #expect(judgeKey == nil)
        }
    }
}
#endif
