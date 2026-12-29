// DataRetentionTests+ApplyActions.swift
//
// The apply actions with an injected mover (never the real Trash).
// Part of the DataRetentionTests suite (described in DataRetentionTests.swift).

import Testing
import Foundation
@testable import MootInstallerCore

extension DataRetentionTests {

    // MARK: - Apply actions (injected mover; never the real Trash)

    @Test("uninstall trashes external owned files and preserves unrelated siblings")
    func uninstallTrashScope() throws {
        let dir = try makeDataDir("uninstall")
        defer { try? FileManager.default.removeItem(at: dir) }
        let external = try makeDataDir("uninstall-external")
        defer { try? FileManager.default.removeItem(at: external) }
        let fm = FileManager.default
        let inTree = dir.appendingPathComponent("databases/default/estate.sqlite")
        let externalDB = external.appendingPathComponent("work/estate.sqlite")
        let externalWAL = external.appendingPathComponent("work/estate.sqlite-wal")
        let sentinel = external.appendingPathComponent("work/unrelated.txt")
        let absentExternalDB = external.appendingPathComponent("absent/estate.sqlite")
        for file in [inTree, externalDB, externalWAL, sentinel] {
            try fm.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
            fm.createFile(atPath: file.path, contents: Data("x".utf8))
        }

        let recorder = MoveRecorder()
        try DataRetention.trashDataDirectory(
            dir,
            registeredEstateFiles: [inTree, externalDB, externalWAL, externalDB, absentExternalDB]
        ) { url in
            recorder.record(url.path)
            try FileManager.default.removeItem(at: url)
        }

        #expect(Set(recorder.moved) == Set([dir.path, externalDB.path, externalWAL.path]))
        #expect(recorder.moved.last == dir.path, "the catalog moves only after external estates")
        #expect(!fm.fileExists(atPath: dir.path))
        #expect(!fm.fileExists(atPath: externalDB.path))
        #expect(fm.fileExists(atPath: sentinel.path), "unrelated sibling files must survive purge")
        #expect(fm.fileExists(atPath: sentinel.deletingLastPathComponent().path),
                "an external estate's user-controlled parent directory must survive")
    }

    @Test("applyReplace moves the estate's files + mgr store, keeps the directory and other estates")
    func applyReplaceScope() throws {
        let dir = try makeDataDir("replace")
        defer { try? FileManager.default.removeItem(at: dir) }
        let fm = FileManager.default
        let estateDir = dir.appendingPathComponent("databases/default", isDirectory: true)
        try fm.createDirectory(at: estateDir, withIntermediateDirectories: true)
        let present = ["estate.sqlite", "estate.sqlite-wal", "estate.vectors.vec", "estate.queue.sqlite", "no-encrypt"]
        for name in present {
            fm.createFile(atPath: estateDir.appendingPathComponent(name).path, contents: Data("x".utf8))
        }
        let estateFiles = (present + ["estate.json", "estate.pid"]).map { estateDir.appendingPathComponent($0) }
        try fm.createDirectory(
            at: dir.appendingPathComponent("databases/work"), withIntermediateDirectories: true)
        fm.createFile(atPath: dir.appendingPathComponent("databases/work/estate.sqlite").path, contents: Data("x".utf8))
        try fm.createDirectory(
            at: dir.appendingPathComponent("moot-mgr"), withIntermediateDirectories: true)

        let recorder = MoveRecorder()
        try DataRetention.applyReplace(estateFiles: estateFiles, configurationDirectory: dir) { url in
            recorder.record(url.lastPathComponent)
            try FileManager.default.removeItem(at: url)
        }
        let moved = recorder.moved
        #expect(Set(moved) == Set(present + ["moot-mgr"]), "every present estate file and the mgr store move; absent files are skipped")
        #expect(fm.fileExists(atPath: estateDir.path), "the estate directory stays for the first serve")
        #expect(fm.fileExists(atPath: dir.appendingPathComponent("databases/work/estate.sqlite").path),
                "other estates are untouched by replace")
    }

    @Test("applyReuse resets only the mgr store")
    func applyReuseScope() throws {
        let dir = try makeDataDir("reuse")
        defer { try? FileManager.default.removeItem(at: dir) }
        let fm = FileManager.default
        let db = dir.appendingPathComponent("databases/default/estate.sqlite")
        try fm.createDirectory(at: db.deletingLastPathComponent(), withIntermediateDirectories: true)
        fm.createFile(atPath: db.path, contents: Data("x".utf8))
        try fm.createDirectory(
            at: dir.appendingPathComponent("moot-mgr"), withIntermediateDirectories: true)

        let recorder = MoveRecorder()
        try DataRetention.applyReuse(configurationDirectory: dir) { url in
            recorder.record(url.lastPathComponent)
            try FileManager.default.removeItem(at: url)
        }
        #expect(recorder.moved == ["moot-mgr"], "reuse must move ONLY the mgr store")
        #expect(fm.fileExists(atPath: db.path), "the adopted estate must stay in place")
    }
}
