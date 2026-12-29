// NovelPoolOptInGateTests.swift
//
// Tests for file-writing submitters injected into NovelTokenCache.
//
// Novel tokens are stored in plaintext, so sharedNovelCache wires the real
// submitter only when LATTICE_POOL_DIR is explicitly set. Without that opt-in
// the submitter is a no-op and novel tokens are never written to disk.
//
// This test verifies that a cache built with a real file submitter writes
// a pool file when it reaches the drain threshold.

import Foundation
import Testing
@testable import LatticeLib

/// Returns a unique temp directory for this test run.
private func makeTempDir(label: String) -> URL {
    let base = FileManager.default.temporaryDirectory
    let dir = base.appendingPathComponent(
        "pool_optin_\(label)_\(Int(Date().timeIntervalSince1970 * 1_000_000))"
    )
    try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir
}

@Suite("NovelPoolOptInGate")
struct NovelPoolOptInGateTests {

    // MARK: - Real submitter: files written on drain

    /// When built with the real local-file submitter (opt-in via a pool dir),
    /// draining at the threshold MUST write a JSON file.
    ///
    /// Opting in via LATTICE_POOL_DIR or an explicit pool dir must produce
    /// observable pool files.
    @Test func real_submitter_writes_file_on_drain() throws {
        let tmpDir = makeTempDir(label: "real")
        defer { try? FileManager.default.removeItem(at: tmpDir) }

        let cache = NovelTokenCache(
            tableVersion: "test-v1",
            platform: "apple",
            taggerVersion: "hmm-viterbi-3",
            submitter: NovelPoolSubmitter.make(poolDirectory: tmpDir, now: { Date(timeIntervalSince1970: 0) })
        )

        // Record exactly the threshold; the drain fires at the threshold.
        for i in 0..<NovelTokenCache.poolSubmitThreshold {
            cache.record(token: "real_token_\(i)", wordClass: .noun)
        }

        // One JSON file must exist in the pool dir.
        let files = try FileManager.default.contentsOfDirectory(
            at: tmpDir,
            includingPropertiesForKeys: nil
        ).filter { $0.pathExtension == "json" }
        #expect(files.count == 1,
                "real submitter must write exactly one JSON file on drain; found: \(files.count)")
        #expect(cache.count == 0,
                "cache must drain to 0 after reaching threshold")
    }
}
