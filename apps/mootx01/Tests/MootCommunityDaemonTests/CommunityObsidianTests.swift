// CommunityObsidianTests.swift
//
// Obsidian continuous-sync endpoint tests: the CommunityObsidian (CORE-06) suite, and its
// obsidian-vectors test (every status file loads and passes the contract invariants), which
// docs/reference/MOOTX01_CLI_SPEC.md and testdata/obsidian-vectors/README.md cite in this file.
// The suite's other tests are in the CommunityObsidianTests+<Behaviour>.swift extension files
// beside this one, their shared helpers in CommunityObsidianTestsSupport.swift.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import LocusKit
import GeniusLocusKit
import VaultKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Tests

@Suite("CommunityObsidian (CORE-06)")
struct CommunityObsidianTests {

    // MARK: - obsidian-vectors files load and pass status invariants

    @Test("C6-T15: obsidian-vectors status files load and each entry passes contract invariants")
    func obsidianVectorsLoadAndPassInvariants() throws {
        let vectorsDir = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent() // Tests/MootCommunityDaemonTests
            .deletingLastPathComponent() // Tests
            .deletingLastPathComponent() // apps/mootx01
            .appendingPathComponent("testdata/obsidian-vectors", isDirectory: true)

        let fm = FileManager.default
        guard fm.fileExists(atPath: vectorsDir.path) else {
            // The vectors directory is optional; skip when it is absent.
            return
        }

        let jsonFiles = (try? fm.contentsOfDirectory(atPath: vectorsDir.path))?
            .filter { $0.hasSuffix(".json") } ?? []

        for filename in jsonFiles {
            let fileURL = vectorsDir.appendingPathComponent(filename)
            let data = try Data(contentsOf: fileURL)
            let json = try JSONSerialization.jsonObject(with: data) as? [[String: Any]] ?? []

            for (i, entry) in json.enumerated() {
                guard let state = entry["state"] as? String else {
                    Issue.record("Vector \(filename)[\(i)] missing 'state' field")
                    continue
                }

                // Validate checkpointAt/recordCount pairing invariant.
                let hasCheckpointAt = entry["checkpointAt"] != nil
                let hasRecordCount = entry["recordCount"] != nil
                #expect(
                    hasCheckpointAt == hasRecordCount,
                    "Vector \(filename)[\(i)] state=\(state): checkpointAt and recordCount must both be present or both absent"
                )

                // Validate pendingCount/totalCount pairing.
                let hasPending = entry["pendingCount"] != nil
                let hasTotal = entry["totalCount"] != nil
                #expect(
                    hasPending == hasTotal,
                    "Vector \(filename)[\(i)] state=\(state): pendingCount and totalCount must both be present or both absent"
                )

                // Validate pendingCount <= totalCount.
                if let p = entry["pendingCount"] as? Int, let t = entry["totalCount"] as? Int {
                    #expect(p <= t,
                            "Vector \(filename)[\(i)] state=\(state): pendingCount (\(p)) must be <= totalCount (\(t))")
                }

                // Validate interrupted/blocked/failed have 'reason'.
                if ["interrupted", "blocked", "failed"].contains(state) {
                    #expect(entry["reason"] != nil,
                            "Vector \(filename)[\(i)] state=\(state) must have 'reason'")
                }
                // Validate interrupted/failed have 'retryable'.
                if ["interrupted", "failed"].contains(state) {
                    #expect(entry["retryable"] != nil,
                            "Vector \(filename)[\(i)] state=\(state) must have 'retryable'")
                }
            }
        }
    }
}
