// SidecarTempIntegrationTests.swift
//
// Integration tests (decision 281) for the ResidentArrayStore sidecar temp:
// each writes real files in a scratch directory and, where a dead writer is
// needed, runs a real child process. The pure keep/delete decision
// (`shouldDiscardTemp`) and the temp-name shape are unit-tested in
// SynapseKitTests/BruteForceIndexTests.swift.
//
// Rust twins: rust/tests/integration/sidecar_temp_tests.rs, same names in
// snake_case.

import Testing
import Foundation
@testable import SynapseKit

@Suite("ResidentArrayStore sidecar temp on real files")
struct SidecarTempIntegrationTests {

    /// A fresh directory for one test; the caller removes it.
    private func scratchDirectory() throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("synapsekit-sidecar-temp-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    /// The pid of a child process that has run and been reaped, so the
    /// liveness probe finds no process with it.
    private func deadPid() throws -> UInt32 {
        let child = Process()
        child.executableURL = URL(fileURLWithPath: "/usr/bin/true")
        try child.run()
        child.waitUntilExit()
        return UInt32(child.processIdentifier)
    }

    /// A temp name in the per-write shape for `pid`, beside `sidecar`.
    private func tempName(beside sidecar: URL, pid: UInt32) -> URL {
        sidecar.deletingLastPathComponent().appendingPathComponent(
            "\(sidecar.lastPathComponent).\(pid).0123456789abcdef0123456789abcdef.1.tmp")
    }

    /// Bytes of a one-record sidecar holding `itemID`, written by a store at
    /// its own path so the bytes are a whole, valid sidecar.
    private func sidecarBytes(itemID: String, in dir: URL) async throws -> Data {
        let url = dir.appendingPathComponent("source-\(itemID).vec")
        let store = ResidentArrayStore(sidecarURL: url)
        try await store.append(
            key: VectorRecordKey(itemID: itemID, vectorIndex: 0, modelID: "model-a", modelVersion: "1"),
            bytes: [UInt8](repeating: 0x5A, count: 32))
        return try Data(contentsOf: url)
    }

    /// A read removes the legacy fixed-name temp and a dead writer's temp; it
    /// keeps this process's own temp, a live writer's temp and the sidecar.
    @Test func readDiscardsTempOfUnfinishedWrite() throws {
        let dir = try scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let sidecar = dir.appendingPathComponent("estate.vectors.vec")
        try Data("not a sidecar".utf8).write(to: sidecar)

        let legacy = dir.appendingPathComponent("estate.vectors.vec.tmp")
        let dead = tempName(beside: sidecar, pid: try deadPid())
        let own = ResidentArrayStore.sidecarTempURL(sidecar)
        // pid 1 always runs; a non-root probe answers EPERM, which counts as alive.
        let live = tempName(beside: sidecar, pid: 1)
        for temp in [legacy, dead, own, live] {
            try Data("half written".utf8).write(to: temp)
        }

        _ = try? ResidentArrayStore.readSidecar(from: sidecar)

        #expect(!FileManager.default.fileExists(atPath: legacy.path), "legacy fixed-name temp discarded")
        #expect(!FileManager.default.fileExists(atPath: dead.path), "a dead writer's temp discarded")
        #expect(FileManager.default.fileExists(atPath: own.path), "this process's own temp kept")
        #expect(FileManager.default.fileExists(atPath: live.path), "a live writer's temp kept")
        #expect(FileManager.default.fileExists(atPath: sidecar.path), "the sidecar itself is untouched")
    }

    /// Two writers of one sidecar each hold their own temp; a read between
    /// their writes and their renames leaves both temps, both renames
    /// succeed, and the sidecar ends as the second writer's array.
    @Test func interleavedWritersBothRenameAndTheSecondWins() async throws {
        let dir = try scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let sidecar = dir.appendingPathComponent("estate.vectors.vec")
        try await sidecarBytes(itemID: "item-zero", in: dir).write(to: sidecar)
        let first = try await sidecarBytes(itemID: "item-first", in: dir)
        let second = try await sidecarBytes(itemID: "item-second", in: dir)

        // Each writer's steps, as writeSidecar runs them: write a fresh temp, then rename it.
        let firstTemp = ResidentArrayStore.sidecarTempURL(sidecar)
        let secondTemp = ResidentArrayStore.sidecarTempURL(sidecar)
        #expect(firstTemp != secondTemp)
        try first.write(to: firstTemp)
        try second.write(to: secondTemp)

        let (seen, _) = try ResidentArrayStore.readSidecar(from: sidecar)
        #expect(seen.keys.map(\.itemID) == ["item-zero"])
        #expect(FileManager.default.fileExists(atPath: firstTemp.path), "the read keeps the first writer's temp")
        #expect(FileManager.default.fileExists(atPath: secondTemp.path), "the read keeps the second writer's temp")

        #expect(rename(firstTemp.path, sidecar.path) == 0, "the first writer's rename succeeds")
        #expect(rename(secondTemp.path, sidecar.path) == 0, "the second writer's rename succeeds")

        let (final, _) = try ResidentArrayStore.readSidecar(from: sidecar)
        #expect(final.keys.map(\.itemID) == ["item-second"])
    }

    /// A load with no sidecar on disk still removes the legacy temp and a dead
    /// writer's temp, keeps a live writer's temp, and starts empty.
    @Test func loadWithNoSidecarDiscardsStaleTemps() async throws {
        let dir = try scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let sidecar = dir.appendingPathComponent("estate.vectors.vec")
        let legacy = dir.appendingPathComponent("estate.vectors.vec.tmp")
        let dead = tempName(beside: sidecar, pid: try deadPid())
        let live = tempName(beside: sidecar, pid: 1)
        for temp in [legacy, dead, live] {
            try Data("half written".utf8).write(to: temp)
        }

        let store = ResidentArrayStore(sidecarURL: sidecar)
        try await store.load()

        #expect(!FileManager.default.fileExists(atPath: legacy.path), "legacy fixed-name temp discarded")
        #expect(!FileManager.default.fileExists(atPath: dead.path), "a dead writer's temp discarded")
        #expect(FileManager.default.fileExists(atPath: live.path), "a live writer's temp kept")
        #expect(!FileManager.default.fileExists(atPath: sidecar.path), "no sidecar is created")
        #expect(await store.snapshot().count == 0)
    }
}
