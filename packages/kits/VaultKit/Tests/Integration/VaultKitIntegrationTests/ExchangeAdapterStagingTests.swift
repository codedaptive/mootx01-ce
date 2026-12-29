import Foundation
import Testing
@testable import VaultKit

@Suite struct ExchangeAdapterStagingTests {
    private let note = NoteIR(stableSourceKey: "n1", body: [Block(text: "hello")])

    // Rust's link_at_stage_path_is_refused has no Swift twin: Swift chooses a fresh
    // UUID internally, with no seam to plant a link; O_EXCL | O_NOFOLLOW refuses
    // any entry already at that stage path.
    @Test(arguments: ["live", "dangling"], ["fromIR", "stageAndRename"])
    func linkAtDestinationIsRefusedAndStageRemoved(link: String, entryPoint: String) throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("exchange-staging-\(UUID())", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let dir = root.appendingPathComponent("exports", isDirectory: true)
        let outside = root.appendingPathComponent("outside.txt")
        let target = dir.appendingPathComponent("export.json")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        if link == "live" {
            try Data("original".utf8).write(to: outside)
        }
        try FileManager.default.createSymbolicLink(at: target, withDestinationURL: outside)

        #expect(throws: VaultKitError.exportTargetExists(target.path)) {
            if entryPoint == "fromIR" {
                try ExchangeAdapter().fromIR([note], to: target)
            } else {
                try ExchangeAdapter.stageAndRename(Data("{}".utf8), to: target)
            }
        }

        if link == "live" {
            #expect(try Data(contentsOf: outside) == Data("original".utf8))
        } else {
            #expect(!FileManager.default.fileExists(atPath: outside.path))
        }
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: target.path) == outside.path)
        #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path) == ["export.json"])
    }

    @Test func stageAndRenameWritesOwnerOnlyAndLeavesNoStage() throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("exchange-staging-\(UUID())", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let target = dir.appendingPathComponent("export.json")

        try ExchangeAdapter.stageAndRename(Data("{}".utf8), to: target)

        #expect(try Data(contentsOf: target) == Data("{}".utf8))
        let attributes = try FileManager.default.attributesOfItem(atPath: target.path)
        let permissions = try #require(attributes[.posixPermissions] as? Int)
        #expect(permissions & 0o777 == 0o600)
        #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path) == ["export.json"])
    }

    @Test(arguments: ["file", "directory"], ["fromIR", "stageAndRename"])
    func existingEntryAtTargetIsRefusedAndStageRemoved(kind: String, entryPoint: String) throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("exchange-staging-\(UUID())", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let target = dir.appendingPathComponent("export.json")
        if kind == "file" {
            try Data("original".utf8).write(to: target)
            try FileManager.default.setAttributes([.posixPermissions: 0o644], ofItemAtPath: target.path)
        } else {
            try FileManager.default.createDirectory(at: target, withIntermediateDirectories: false)
            try Data("child".utf8).write(to: target.appendingPathComponent("child.txt"))
        }

        #expect(throws: VaultKitError.exportTargetExists(target.path)) {
            if entryPoint == "fromIR" {
                try ExchangeAdapter().fromIR([note], to: target)
            } else {
                try ExchangeAdapter.stageAndRename(Data("{}".utf8), to: target)
            }
        }

        let attributes = try FileManager.default.attributesOfItem(atPath: target.path)
        if kind == "file" {
            #expect(attributes[.type] as? FileAttributeType == .typeRegular)
            #expect(try Data(contentsOf: target) == Data("original".utf8))
            let permissions = try #require(attributes[.posixPermissions] as? Int)
            #expect(permissions & 0o777 == 0o644)
        } else {
            #expect(attributes[.type] as? FileAttributeType == .typeDirectory)
            #expect(try FileManager.default.contentsOfDirectory(atPath: target.path) == ["child.txt"])
            #expect(try Data(contentsOf: target.appendingPathComponent("child.txt")) == Data("child".utf8))
        }
        #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path) == ["export.json"])
    }

    @Test(arguments: [false, true])
    func fallsBackToExclusiveCreateWhenLinksAreUnsupported(targetExists: Bool) throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("exchange-staging-\(UUID())", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let target = dir.appendingPathComponent("export.json")
        let stage = dir.appendingPathComponent("export.json.stage.tmp")
        let data = Data("exported".utf8)
        try data.write(to: stage)
        if targetExists {
            try Data("original".utf8).write(to: target)
            try FileManager.default.setAttributes([.posixPermissions: 0o644], ofItemAtPath: target.path)
            #expect(throws: VaultKitError.exportTargetExists(target.path)) {
                try ExchangeAdapter.publishExclusive(data, stage: stage, to: target, link: { _, _ in ENOTSUP })
            }
            #expect(try Data(contentsOf: target) == Data("original".utf8))
            let attributes = try FileManager.default.attributesOfItem(atPath: target.path)
            let permissions = try #require(attributes[.posixPermissions] as? Int)
            #expect(permissions & 0o777 == 0o644)
        } else {
            try ExchangeAdapter.publishExclusive(data, stage: stage, to: target, link: { _, _ in ENOTSUP })
            #expect(try Data(contentsOf: target) == Data("exported".utf8))
            let attributes = try FileManager.default.attributesOfItem(atPath: target.path)
            let permissions = try #require(attributes[.posixPermissions] as? Int)
            #expect(permissions & 0o777 == 0o600)
            #expect(!FileManager.default.fileExists(atPath: stage.path))
        }
    }

    @Test func exportedFileIsOwnerOnly() throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("exchange-staging-\(UUID())", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let output = dir.appendingPathComponent("export.json")

        try ExchangeAdapter().fromIR([note], to: output)

        let attributes = try FileManager.default.attributesOfItem(atPath: output.path)
        let permissions = try #require(attributes[.posixPermissions] as? Int)
        #expect(permissions & 0o777 == 0o600, "actual mode: \(String(permissions & 0o777, radix: 8))")
        #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path) == ["export.json"])
    }

    @Test func linkAtOldFixedStageNameIsNotFollowed() throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("exchange-staging-\(UUID())", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let dir = root.appendingPathComponent("exports", isDirectory: true)
        let outside = root.appendingPathComponent("outside.txt")
        let output = dir.appendingPathComponent("export.json")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        try Data("original".utf8).write(to: outside)
        try FileManager.default.createSymbolicLink(
            at: dir.appendingPathComponent("export.json.tmp"), withDestinationURL: outside)

        try ExchangeAdapter().fromIR([note], to: output)

        #expect(try Data(contentsOf: outside) == Data("original".utf8))
        let attributes = try FileManager.default.attributesOfItem(atPath: output.path)
        #expect(attributes[.type] as? FileAttributeType == .typeRegular)
        // The canonical encode (ExchangeAdapter.encode): entries sorted by id, keys
        // sorted, compact, default extended keys omitted, name from the file stem,
        // no trailing newline. The Rust twin asserts the same bytes.
        #expect(try String(contentsOf: output, encoding: .utf8)
            == #"{"entries":[{"content":"hello","id":"n1"}],"name":"export"}"#)
    }
}
