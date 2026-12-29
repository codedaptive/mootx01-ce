import Foundation
import Testing
@testable import MootInstallerCore

extension CodexMemoryTests {
    enum Seed: Sendable { case absent, garbage, config(CodexMemoryConfiguration) }
    enum JSONAfter: Sendable { case unchanged, absent, disabled }
    typealias Expected = Result<CodexMemoryDisable.Outcome, CodexMemoryDisable.Failure>

    struct DisableCase: Sendable, CustomTestStringConvertible {
        var testDescription: String
        var json: Seed
        var toml: String?
        var codexHome: String?
        var tomlMode: Int?
        var dirMode: Int?
        var expected: @Sendable (_ json: String, _ toml: String) -> Expected
        var jsonAfter: JSONAfter
        var tomlAfter: String?
    }

    static let disableToml = "model = \"gpt-5\"\n\n[features]\nmemories = false\nshell_snapshot = true\n\n"
        + "[memories]\ngenerate_memories = false\nuse_memories = false\n\n[other]\nvalue = \"keep\"\n"
    static let restoredToml = "model = \"gpt-5\"\n\n[features]\nmemories = true\nshell_snapshot = true\n\n"
        + "[memories]\nuse_memories = true\n\n[other]\nvalue = \"keep\"\n"
    static let snapshot = [
        "features.memories": CodexPriorSetting(existed: true, rawValue: "true"),
        "memories.generate_memories": CodexPriorSetting(existed: false, rawValue: nil),
        "memories.use_memories": CodexPriorSetting(existed: true, rawValue: "true"),
    ]
    static let mootOnly = CodexMemoryConfiguration(
        mode: .mootOnly, automaticRecall: true, nativeMemorySnapshot: snapshot)

    static let disableCases: [DisableCase] = [
        DisableCase(testDescription: "config.json absent", json: .absent, toml: nil,
                    expected: { _, _ in .success(.alreadyDisabled) }, jsonAfter: .absent, tomlAfter: nil),
        DisableCase(testDescription: "enabled false", json: .config(.init(enabled: false)), toml: disableToml,
                    expected: { _, _ in .success(.alreadyDisabled) }, jsonAfter: .unchanged, tomlAfter: disableToml),
        DisableCase(testDescription: "augment", json: .config(.init(automaticRecall: true)), toml: disableToml,
                    expected: { _, _ in .success(.disabled) }, jsonAfter: .disabled, tomlAfter: disableToml),
        DisableCase(testDescription: "moot-only restores", json: .config(mootOnly), toml: disableToml,
                    expected: { _, t in .success(.restored(codexConfig: t)) },
                    jsonAfter: .disabled, tomlAfter: restoredToml),
        DisableCase(testDescription: "CODEX_HOME honoured", json: .config(mootOnly), toml: disableToml,
                    codexHome: "custom-codex", expected: { _, t in .success(.restored(codexConfig: t)) },
                    jsonAfter: .disabled, tomlAfter: restoredToml),
        DisableCase(testDescription: "moot-only without snapshot", json: .config(.init(mode: .mootOnly)),
                    toml: disableToml, expected: { _, _ in .success(.snapshotMissing) },
                    jsonAfter: .disabled, tomlAfter: disableToml),
        DisableCase(testDescription: "config.toml absent", json: .config(mootOnly), toml: nil,
                    expected: { _, t in .success(.codexConfigAbsent(codexConfig: t)) },
                    jsonAfter: .disabled, tomlAfter: nil),
        DisableCase(testDescription: "garbage config.json", json: .garbage, toml: disableToml,
                    expected: { j, _ in .failure(.unreadableSnapshot(path: j)) },
                    jsonAfter: .unchanged, tomlAfter: disableToml),
        DisableCase(testDescription: "config.toml unreadable", json: .config(mootOnly), toml: disableToml,
                    tomlMode: 0o000, expected: { _, t in .failure(.unreadableCodexConfig(path: t)) },
                    jsonAfter: .unchanged, tomlAfter: disableToml),
        DisableCase(testDescription: "config.toml read-only", json: .config(mootOnly), toml: disableToml,
                    tomlMode: 0o400, expected: { _, t in .failure(.unwritableCodexConfig(path: t)) },
                    jsonAfter: .unchanged, tomlAfter: disableToml),
        DisableCase(testDescription: "codex dir read-only", json: .config(mootOnly), toml: disableToml,
                    tomlMode: 0o600, dirMode: 0o500, expected: { _, t in .failure(.writeFailed(path: t)) },
                    jsonAfter: .unchanged, tomlAfter: disableToml),
    ]

    @Test("CodexMemoryDisable.run", arguments: disableCases)
    func codexMemoryDisableRun(_ row: DisableCase) throws {
        let fm = FileManager.default
        let home = try sandbox()
        let jsonURL = home.appendingPathComponent(".mootx01/codex-memory/config.json")
        let codexDir = home.appendingPathComponent(row.codexHome ?? ".codex")
        let tomlURL = codexDir.appendingPathComponent("config.toml")
        defer {
            try? fm.setAttributes([.posixPermissions: 0o700], ofItemAtPath: codexDir.path)
            try? fm.setAttributes([.posixPermissions: 0o600], ofItemAtPath: tomlURL.path)
            try? fm.removeItem(at: home)
        }
        try fm.createDirectory(at: jsonURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        try fm.createDirectory(at: codexDir, withIntermediateDirectories: true)
        switch row.json {
        case .absent: break
        case .garbage: try Data("{ not json".utf8).write(to: jsonURL)
        case .config(let config): try JSONEncoder().encode(config).write(to: jsonURL)
        }
        if let toml = row.toml { try Data(toml.utf8).write(to: tomlURL) }
        let jsonBefore = try? Data(contentsOf: jsonURL)
        if let mode = row.tomlMode { try fm.setAttributes([.posixPermissions: mode], ofItemAtPath: tomlURL.path) }
        if let mode = row.dirMode { try fm.setAttributes([.posixPermissions: mode], ofItemAtPath: codexDir.path) }
        let env = row.codexHome.map { _ in ["CODEX_HOME": codexDir.path] } ?? [:]

        let result = Result { try CodexMemoryDisable.run(homeDirectory: home, environment: env) }
            .mapError { $0 as? CodexMemoryDisable.Failure ?? .writeFailed(path: "unexpected \($0)") }

        try fm.setAttributes([.posixPermissions: 0o700], ofItemAtPath: codexDir.path)
        if row.toml != nil { try fm.setAttributes([.posixPermissions: 0o600], ofItemAtPath: tomlURL.path) }
        #expect(result == row.expected(jsonURL.path, tomlURL.path))
        if case .failure(let failure) = result, case .failure(let wanted) = row.expected(jsonURL.path, tomlURL.path) {
            let path = switch wanted {
            case .unreadableSnapshot(let path), .unreadableCodexConfig(let path),
                 .unwritableCodexConfig(let path), .writeFailed(let path): path
            }
            #expect(failure.description.contains(path))
        }
        switch row.jsonAfter {
        case .absent: #expect(!fm.fileExists(atPath: jsonURL.path))
        case .unchanged: #expect(try Data(contentsOf: jsonURL) == jsonBefore)
        case .disabled:
            let saved = try JSONDecoder().decode(CodexMemoryConfiguration.self, from: Data(contentsOf: jsonURL))
            #expect(!saved.enabled && !saved.automaticRecall && saved.nativeMemorySnapshot == nil)
        }
        #expect((try? String(contentsOf: tomlURL, encoding: .utf8)) == row.tomlAfter)
    }
}
