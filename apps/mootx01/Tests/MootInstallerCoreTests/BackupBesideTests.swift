import Foundation
import Testing
@testable import MootInstallerCore

@Suite("BackupBeside")
struct BackupBesideTests {
    @Test("stamp", arguments: [
        (0.0, "19700101-000000"),
        (1_700_000_000.0, "20231114-221320"),
    ])
    func stamp(seconds: Double, expected: String) {
        #expect(BackupBeside.stamp(Date(timeIntervalSince1970: seconds)) == expected)
    }

    @Test("copy", arguments: BackupBesideSetup.allCases)
    func copy(setup: BackupBesideSetup) throws {
        let dir = try makeSandboxDir(tag: "backup-beside")
        defer {
            try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: dir.path)
            cleanupSandbox(dir)
        }
        let source = dir.appendingPathComponent("config.toml")
        let expectedURL = dir.appendingPathComponent("config.toml.bak-20231114-221320")
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        if setup == .directory {
            let nested = source.appendingPathComponent("nested", isDirectory: true)
            try FileManager.default.createDirectory(at: nested, withIntermediateDirectories: true)
            try Data("leaf".utf8).write(to: nested.appendingPathComponent("leaf.txt"))
        } else if setup != .absent {
            try Data("new".utf8).write(to: source)
        }

        switch setup {
        case .absent:
            #expect(try BackupBeside.copy(source, marker: "bak", now: now) == nil)
            #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path).isEmpty)
        case .fresh:
            let made = try BackupBeside.copy(source, marker: "bak", now: now)
            #expect(made?.lastPathComponent == "config.toml.bak-20231114-221320")
            #expect(try Data(contentsOf: expectedURL) == Data("new".utf8))
        case .existingCopy:
            try Data("old".utf8).write(to: expectedURL)
            let made = try BackupBeside.copy(source, marker: "bak", now: now)
            #expect(made?.lastPathComponent == "config.toml.bak-20231114-221320")
            #expect(try Data(contentsOf: expectedURL) == Data("old".utf8))
            #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path).count == 2)
        case .existingDirectoryCopy:
            try FileManager.default.createDirectory(at: expectedURL, withIntermediateDirectories: true)
            try Data("old".utf8).write(to: expectedURL.appendingPathComponent("inside.txt"))
            let made = try BackupBeside.copy(source, marker: "bak", now: now)
            #expect(made?.lastPathComponent == "config.toml.bak-20231114-221320")
            #expect(try FileManager.default.contentsOfDirectory(atPath: expectedURL.path) == ["inside.txt"])
            #expect(try Data(contentsOf: expectedURL.appendingPathComponent("inside.txt")) == Data("old".utf8))
            #expect(try Data(contentsOf: source) == Data("new".utf8))
        case .directory:
            let made = try BackupBeside.copy(source, marker: "bak", now: now)
            #expect(made?.lastPathComponent == "config.toml.bak-20231114-221320")
            #expect(try Data(contentsOf: expectedURL.appendingPathComponent("nested/leaf.txt")) == Data("leaf".utf8))
        case .copyFails:
            try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: dir.path)
            #expect(throws: (any Error).self) {
                try BackupBeside.copy(source, marker: "bak", now: now)
            }
            #expect(!FileManager.default.fileExists(atPath: expectedURL.path))
        }
    }
}
