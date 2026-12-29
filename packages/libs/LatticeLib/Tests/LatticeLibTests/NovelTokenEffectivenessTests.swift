// NovelTokenEffectivenessTests.swift
//
// Force-tests proving the novel-token learning loop is EFFECTIVE end-to-end
// (cookbook §1.3/§2.2/§10).
//
// The loop has two edges:
//
//   WRITE EDGE: write a PoolSubmission JSON directly to the pool directory
//               (bypassing NovelTokenCache threshold) → PoolReducer.reduce
//               seeds writable artifact + merges token → artifact updated.
//
//   READ EDGE:  load the writable artifact into a fresh WordClassTable
//               (simulating a new-process load via loadWithPrecedence) →
//               previously-novel token is now table-resident → wordClass
//               fast path returns its class directly.
//
// These tests cover the CROSS-RELOAD read edge by loading the writable
// artifact into a fresh WordClassTable and asserting membership. Live
// in-session swap is a separate, shipped path (WordClassTableCache.swap),
// covered by LiveTableSwapTests; the cross-reload read tested here is its
// own still-valid path, not a substitute for it.
//
// Force-test contract:
//   - begin from bundled table → novel token absent.
//   - write PoolSubmission JSON directly → pool file on disk.
//   - run reduce → seeds-if-absent + merges + writes writable artifact.
//   - reload tagger (fresh WordClassTable from writable path) → token NOW classified.
//   - writable artifact seeded when absent (no tableReadFailed).
//   - bundled fallback when no writable artifact exists.
//   - idempotent re-reduce.
//   - S-25 load path: a writable artifact stamped with another table version is
//     quarantined and the bundled table is seeded; an absent artifact is not written.

import Foundation
import Testing
@testable import LatticeLib

// ─── Helpers ──────────────────────────────────────────────────────────────────

private func makeTempLatticeDir(suffix: String) -> (pool: URL, tableArtifact: URL) {
    let base = FileManager.default.temporaryDirectory
        .appendingPathComponent("lattice_effectiveness_\(suffix)_\(Int(Date().timeIntervalSince1970 * 1_000_000))")
    let pool = base.appendingPathComponent("pool", isDirectory: true)
    let artifact = base.appendingPathComponent("WordClassTable.json")
    try? FileManager.default.createDirectory(at: base, withIntermediateDirectories: true)
    return (pool, artifact)
}

private func removeTempLatticeDir(_ url: URL) {
    try? FileManager.default.removeItem(at: url.deletingLastPathComponent())
}

/// A version that differs from the bundled one. Stands in for the version an
/// older bundled table left on a writable artifact (S-25). Each S-25 test asserts
/// that it differs from the bundled version before relying on it.
private let staleVersion = "0.9.0"

/// Writes a writable artifact at `url` stamped with `version`, the shape an
/// older bundled table left behind (S-25).
private func plantArtifact(at url: URL, version: String, nouns: [String], verbs: [String]) throws {
    let table = WordClassTable(
        tableVersion: version,
        minOSVersion: "17.0",
        snapshotDate: "2026-01-01",
        nouns: nouns,
        verbs: verbs
    )
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
    try encoder.encode(table).write(to: url, options: .atomic)
}

/// Loads a WordClassTable from an arbitrary URL, returning nil if absent or malformed.
private func loadTable(at url: URL) -> WordClassTable? {
    guard let data = try? Data(contentsOf: url) else { return nil }
    return try? JSONDecoder().decode(WordClassTable.self, from: data)
}

/// Exercises the environment-only `loadWithPrecedence()` seam against a fresh
/// writable artifact, never the developer's per-user lattice folder. The
/// process-wide setup first pins the shared cache to its no-op submitter and
/// seeds the table under the process temp base, so neither lazy singleton can
/// initialize during this per-call redirect.
///
/// Callers belong to one `.serialized` suite because the environment variable
/// is process-wide. The prior temp redirect is restored before this helper's
/// directory is removed, on return or throw; the variable is never unset here.
private func withIsolatedLatticeDir(_ body: (URL) throws -> Void) throws {
    try LatticeTestEnvironment.prepare()

    let base = FileManager.default.temporaryDirectory
        .appendingPathComponent("lattice_effectiveness_env_\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: base, withIntermediateDirectories: true)
    let pool = base.appendingPathComponent("pool", isDirectory: true)

    let key = "LATTICE_POOL_DIR"
    let previous = try #require(
        ProcessInfo.processInfo.environment[key],
        "the process-wide setup must leave a temp pool redirect set"
    )
    try #require(setenv(key, pool.path, 1) == 0, "must redirect the per-call writable artifact")
    defer {
        setenv(key, previous, 1)
        try? FileManager.default.removeItem(at: base)
    }

    // Guard the redirect before anything is written: the artifact must resolve
    // to the temp base, never to the per-user lattice folder.
    let artifactURL = NovelPoolSubmitter.tableArtifactURL()
    try #require(
        artifactURL.standardizedFileURL
            == base.appendingPathComponent("WordClassTable.json").standardizedFileURL,
        "tableArtifactURL must resolve inside the temp dir, got \(artifactURL.path)"
    )
    try body(artifactURL)
}

// ─── Suite ────────────────────────────────────────────────────────────────────

// `.serialized`: the load-precedence tests set the process-wide
// LATTICE_POOL_DIR (see `withIsolatedLatticeDir`); they must not overlap.
@Suite("Novel token effectiveness (end-to-end loop, cookbook §1.3/§2.2/§10)", .serialized)
struct NovelTokenEffectivenessTests {
    init() throws {
        try LatticeTestEnvironment.prepare()
    }

    // MARK: - 1. End-to-end: novel token learned across reload boundary

    @Test("force: novel token learned — tag → accumulate → reduce → reload → classified")
    func endToEndNovelTokenLearned() throws {
        let (poolDir, artifactURL) = makeTempLatticeDir(suffix: "e2e")
        defer { removeTempLatticeDir(poolDir) }

        // PRE-CONDITION: "quasar" must not be in the bundled table.
        let bundled = try #require(
            WordClassTable.loadBundled(),
            "bundled WordClassTable must load"
        )
        #expect(!bundled.nouns.contains("quasar"), "precondition: quasar absent from bundled table")
        #expect(!bundled.verbs.contains("quasar"), "precondition: quasar absent from bundled verbs")

        // PRE-CONDITION: no writable artifact at our test path (clean slate).
        #expect(!FileManager.default.fileExists(atPath: artifactURL.path),
                "precondition: no writable artifact yet")

        // ACCUMULATE: write a pool submission containing "quasar" as NOUN.
        // We write the pool JSON directly rather than going through the
        // NovelTokenCache threshold so this test has no dependency on the
        // threshold constant (which is a separate contract).
        let submission = PoolSubmission(
            tableVersion: bundled.tableVersion,
            platform: "apple",
            taggerVersion: "15.0.0",
            entries: [
                PoolEntry(token: "quasar", tag: "NOUN"),
                PoolEntry(token: "nebula", tag: "NOUN"),
                PoolEntry(token: "photon", tag: "NOUN"),
            ]
        )
        let submissionData = try JSONEncoder().encode(submission)
        try FileManager.default.createDirectory(at: poolDir, withIntermediateDirectories: true)
        try submissionData.write(to: poolDir.appendingPathComponent("pool_test_001.json"))

        // REDUCE: seed-if-absent + merge novel tokens + write writable artifact.
        let now = Date()
        let result = try PoolReducer.reduce(
            poolDirectory: poolDir,
            tableArtifactURL: artifactURL,
            now: now,
            maxFiles: .max
        )

        // REDUCE RESULT: writable artifact was seeded, file consumed, tokens merged.
        #expect(result.consumed == 1, "pool file must be consumed")
        #expect(result.quarantined == 0, "no quarantine")
        #expect(result.nounsAdded == 3, "quasar + nebula + photon merged as nouns")
        #expect(result.verbsAdded == 0)

        // WRITABLE ARTIFACT: must exist after reduce.
        #expect(FileManager.default.fileExists(atPath: artifactURL.path),
                "writable artifact must exist after reduce")

        // RELOAD TAGGER: load the writable artifact as a fresh WordClassTable,
        // simulating a new-process load where loadWithPrecedence() would return
        // the merged table. This exercises the cross-reload read edge; live
        // in-session swap (WordClassTableCache.swap) is a separate shipped path
        // covered by LiveTableSwapTests.
        let merged = try #require(
            loadTable(at: artifactURL),
            "writable artifact must be a valid WordClassTable"
        )

        // EFFECTIVENESS PROOF: previously-novel tokens are now table-resident.
        #expect(merged.nouns.contains("quasar"),
                "quasar must be classified as noun from the merged table (learned)")
        #expect(merged.nouns.contains("nebula"),
                "nebula must be classified as noun from the merged table")
        #expect(merged.nouns.contains("photon"),
                "photon must be classified as noun from the merged table")

        // PRESERVATION: bundled tokens are preserved in the merged artifact.
        for noun in bundled.nouns {
            #expect(merged.nouns.contains(noun),
                    "bundled noun '\(noun)' must be preserved in merged table")
        }
        for verb in bundled.verbs {
            #expect(merged.verbs.contains(verb),
                    "bundled verb '\(verb)' must be preserved in merged table")
        }
    }

    // MARK: - 2. Seed-if-absent: first reduce creates writable artifact from bundled

    @Test("seed-if-absent: reduce creates writable artifact when none exists")
    func seedIfAbsentCreatesArtifact() throws {
        let (poolDir, artifactURL) = makeTempLatticeDir(suffix: "seed")
        defer { removeTempLatticeDir(poolDir) }

        let bundled = try #require(WordClassTable.loadBundled())

        // Write a pool submission so reduce has something to do.
        let submission = PoolSubmission(
            tableVersion: bundled.tableVersion,
            platform: "other",
            taggerVersion: "hmm-viterbi-1",
            entries: [PoolEntry(token: "magnetar", tag: "NOUN")]
        )
        let data = try JSONEncoder().encode(submission)
        try FileManager.default.createDirectory(at: poolDir, withIntermediateDirectories: true)
        try data.write(to: poolDir.appendingPathComponent("pool_test_seed.json"))

        // Confirm writable artifact is absent before reduce.
        #expect(!FileManager.default.fileExists(atPath: artifactURL.path),
                "precondition: no artifact before reduce")

        let result = try PoolReducer.reduce(
            poolDirectory: poolDir,
            tableArtifactURL: artifactURL,
            now: Date(),
            maxFiles: .max
        )

        // reduce must not have thrown tableReadFailed.
        #expect(result.consumed == 1, "file consumed after seed")
        #expect(result.nounsAdded == 1, "magnetar merged")

        // Artifact must now exist and contain all bundled tokens + magnetar.
        let merged = try #require(loadTable(at: artifactURL))
        #expect(merged.nouns.contains("magnetar"),
                "magnetar must be in merged artifact")
        #expect(merged.tableVersion == bundled.tableVersion,
                "table_version must be preserved")
        #expect(merged.minOSVersion == bundled.minOSVersion,
                "min_os_version must be preserved")
    }

    // MARK: - 3. Load precedence: writable artifact takes priority over bundled

    @Test("load precedence: loadWithPrecedence returns writable artifact when present")
    func loadPrecedenceWritableFirst() throws {
        // Build a modified table that is distinct from the bundled table.
        let bundled = try #require(WordClassTable.loadBundled())

        // Confirm "xenolith" is not in the bundled table (novel test token).
        #expect(!bundled.nouns.contains("xenolith"),
                "precondition: xenolith absent from bundled table")

        // Write a mock "merged" artifact at the redirected writable artifact
        // path (a fresh temp dir) so loadWithPrecedence picks it up.
        try withIsolatedLatticeDir { artifactURL in
            let modified = WordClassTable(
                tableVersion: bundled.tableVersion,
                minOSVersion: bundled.minOSVersion,
                snapshotDate: "2099-01-01",
                nouns: bundled.nouns + ["xenolith"],
                verbs: bundled.verbs
            )
            let encoder = JSONEncoder()
            encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
            let modData = try encoder.encode(modified)
            try modData.write(to: artifactURL, options: .atomic)

            // loadWithPrecedence must return the writable (modified) artifact.
            let loaded = try #require(
                WordClassTable.loadWithPrecedence(),
                "loadWithPrecedence must return a table"
            )
            #expect(loaded.snapshotDate == "2099-01-01",
                    "loadWithPrecedence must prefer the writable artifact (snapshot_date mismatch)")
            #expect(loaded.nouns.contains("xenolith"),
                    "writable artifact's novel token must be present in loaded table")
        }
    }

    // MARK: - 4. Bundled fallback when no writable artifact

    @Test("bundled fallback: loadWithPrecedence falls back to bundled when no writable artifact")
    func loadPrecedenceFallsBackToBundled() throws {
        // The redirected artifact path is in a fresh temp dir, so no writable
        // artifact exists there and the fallback is exercised on every run.
        try withIsolatedLatticeDir { artifactURL in
            #expect(!FileManager.default.fileExists(atPath: artifactURL.path),
                    "precondition: no writable artifact at the redirected path")

            let loaded = try #require(
                WordClassTable.loadWithPrecedence(),
                "loadWithPrecedence must return bundled table when no writable artifact"
            )
            let bundled = try #require(WordClassTable.loadBundled())
            #expect(loaded.tableVersion == bundled.tableVersion,
                    "fallback must return bundled table version")
            #expect(loaded.snapshotDate == bundled.snapshotDate,
                    "fallback must return bundled snapshot_date")
        }
    }

    // MARK: - 5. Idempotent re-reduce on drained pool

    @Test("idempotent: re-reduce on drained pool does not corrupt the artifact")
    func idempotentReReduce() throws {
        let (poolDir, artifactURL) = makeTempLatticeDir(suffix: "idem")
        defer { removeTempLatticeDir(poolDir) }

        let bundled = try #require(WordClassTable.loadBundled())

        // First reduce: seeds artifact + merges one token.
        let submission = PoolSubmission(
            tableVersion: bundled.tableVersion,
            platform: "other",
            taggerVersion: "hmm-viterbi-1",
            entries: [PoolEntry(token: "pulsar", tag: "NOUN")]
        )
        let data = try JSONEncoder().encode(submission)
        try FileManager.default.createDirectory(at: poolDir, withIntermediateDirectories: true)
        try data.write(to: poolDir.appendingPathComponent("pool_idem.json"))

        let r1 = try PoolReducer.reduce(
            poolDirectory: poolDir,
            tableArtifactURL: artifactURL,
            now: Date(),
            maxFiles: .max
        )
        #expect(r1.consumed == 1, "first reduce: file consumed")

        let afterFirst = try #require(loadTable(at: artifactURL))
        #expect(afterFirst.nouns.contains("pulsar"), "pulsar in table after first reduce")

        // Second reduce: pool is drained — must be a no-op that leaves artifact intact.
        let r2 = try PoolReducer.reduce(
            poolDirectory: poolDir,
            tableArtifactURL: artifactURL,
            now: Date(),
            maxFiles: .max
        )
        #expect(r2.isNoop, "second reduce on drained pool must be no-op")

        // Artifact must still contain all prior learning.
        let afterSecond = try #require(loadTable(at: artifactURL))
        #expect(afterSecond.nouns.contains("pulsar"),
                "pulsar must still be in artifact after re-reduce")
        #expect(afterSecond.nouns.count == afterFirst.nouns.count,
                "no tokens added or removed on no-op re-reduce")
    }

    // MARK: - 6. wordClass fast-path via pool → reduce → fresh table load

    @Test("force: pool submission → reduce → fresh table load → wordClass returns class (learned)")
    func wordClassViaFreshTableLoad() throws {
        let (poolDir, artifactURL) = makeTempLatticeDir(suffix: "wc")
        defer { removeTempLatticeDir(poolDir) }

        let bundled = try #require(WordClassTable.loadBundled())

        // "brachiosaurus" is comically unlikely to be in the bundled test table.
        #expect(!bundled.nouns.contains("brachiosaurus"),
                "precondition: brachiosaurus absent from bundled table")

        // Submit it as a NOUN.
        let submission = PoolSubmission(
            tableVersion: bundled.tableVersion,
            platform: "other",
            taggerVersion: "hmm-viterbi-1",
            entries: [PoolEntry(token: "brachiosaurus", tag: "NOUN")]
        )
        let data = try JSONEncoder().encode(submission)
        try FileManager.default.createDirectory(at: poolDir, withIntermediateDirectories: true)
        try data.write(to: poolDir.appendingPathComponent("pool_wc.json"))

        // Reduce.
        _ = try PoolReducer.reduce(
            poolDirectory: poolDir,
            tableArtifactURL: artifactURL,
            now: Date(),
            maxFiles: .max
        )

        // Simulate NEXT PROCESS LOAD: load the merged table fresh from the
        // writable artifact (this is what loadWithPrecedence returns when the
        // artifact exists at the real production path). Check membership directly
        // on the freshly loaded table — this is the cross-reload read edge;
        // live in-session swap (WordClassTableCache.swap) is covered by
        // LiveTableSwapTests.
        let merged = try #require(loadTable(at: artifactURL))
        let nounSet = Set(merged.nouns)
        let verbSet = Set(merged.verbs)

        // wordClass logic: verb-first, then noun (matches LatticeLib.wordClass).
        let resolved: WordClass = verbSet.contains("brachiosaurus") ? .verb
            : nounSet.contains("brachiosaurus") ? .noun
            : .other

        #expect(resolved == .noun,
                "brachiosaurus must resolve to .noun from the merged table on reload (learned, not novel)")
    }

    // MARK: - 7. S-25 load path: a stale writable artifact is quarantined and reseeded (T1)

    @Test("S-25 load path: a stale artifact on the load path is quarantined and the bundled table goes live")
    func staleArtifactOnLoadPathIsQuarantinedAndBundledTableGoesLive() throws {
        // S-25: loadWithPrecedence checks the writable artifact's version at process
        // start. A stale artifact moves to <pool>/quarantine/, a fresh copy of the
        // bundled table becomes the artifact (I-6), and the stale learned token is
        // not carried forward.
        try withIsolatedLatticeDir { artifactURL in
            let bundled = try #require(WordClassTable.loadBundled(), "bundled WordClassTable must load")
            #expect(bundled.tableVersion != staleVersion,
                    "precondition: the stale version differs from the bundled one")
            #expect(!bundled.nouns.contains("zorblaxnoun"), "precondition: zorblaxnoun absent from bundled table")

            // PLANT: an artifact stamped with an older version, holding one learned token.
            try plantArtifact(
                at: artifactURL,
                version: staleVersion,
                nouns: bundled.nouns + ["zorblaxnoun"],
                verbs: bundled.verbs
            )

            // The pool directory the reconcile quarantines into. It comes from the
            // LATTICE_POOL_DIR that withIsolatedLatticeDir set; it must sit inside the temp dir.
            let pool = NovelPoolSubmitter.poolDirectory()
            let tempBase = artifactURL.deletingLastPathComponent().standardizedFileURL.path
            try #require(pool.standardizedFileURL.path.hasPrefix(tempBase),
                         "pool directory must resolve inside the temp dir, got \(pool.path)")

            // LOAD: process-start precedence.
            let loaded = try #require(WordClassTable.loadWithPrecedence(), "loadWithPrecedence must return a table")
            #expect(loaded.tableVersion == bundled.tableVersion,
                    "the loaded table carries the bundled version")
            #expect(!loaded.nouns.contains("zorblaxnoun"),
                    "the stale artifact's learned token is not loaded")

            // The artifact on disk is now a fresh bundled copy.
            let onDisk = try #require(loadTable(at: artifactURL), "the artifact must be a valid WordClassTable after load")
            #expect(onDisk.tableVersion == bundled.tableVersion, "the artifact on disk carries the bundled version")
            #expect(!onDisk.nouns.contains("zorblaxnoun"), "the artifact on disk lacks the stale learned token")

            // The stale file is kept in quarantine under its own name.
            let quarantined = try #require(
                loadTable(at: pool.appendingPathComponent("quarantine/WordClassTable.json")),
                "the stale artifact must be moved to <pool>/quarantine/WordClassTable.json"
            )
            #expect(quarantined.tableVersion == staleVersion, "the quarantined copy keeps its stale version")
            #expect(quarantined.nouns.contains("zorblaxnoun"), "the quarantined copy keeps the stale learned token")
        }
    }

    @Test("stale artifact in the process-isolated pool is quarantined under LATTICE_POOL_DIR")
    func staleArtifactInIsolatedPoolIsQuarantinedUnderPoolDir() throws {
        let fm = FileManager.default
        let configuredPool = try #require(ProcessInfo.processInfo.environment["LATTICE_POOL_DIR"])
        let pool = NovelPoolSubmitter.poolDirectory().standardizedFileURL
        let tempRoot = pool.deletingLastPathComponent()
        let artifact = NovelPoolSubmitter.tableArtifactURL().standardizedFileURL
        let quarantine = pool.appendingPathComponent("quarantine", isDirectory: true)
        let quarantinedArtifact = quarantine.appendingPathComponent("WordClassTable.json")

        // Require the once-only process redirect, not a per-call environment
        // override, before planting anything on the production default path.
        try #require(pool == URL(fileURLWithPath: configuredPool, isDirectory: true).standardizedFileURL)
        try #require(tempRoot.deletingLastPathComponent() == fm.temporaryDirectory.standardizedFileURL)
        try #require(tempRoot.lastPathComponent.hasPrefix("lattice_tests_\(ProcessInfo.processInfo.processIdentifier)_"))
        try #require(artifact == tempRoot.appendingPathComponent("WordClassTable.json"))
        try #require(quarantine.standardizedFileURL.path.hasPrefix(tempRoot.path + "/"))
        try #require(!fm.fileExists(atPath: artifact.path), "the process artifact starts absent")
        try #require(!fm.fileExists(atPath: quarantine.path), "the process quarantine starts absent")
        defer {
            try? fm.removeItem(at: artifact)
            try? fm.removeItem(at: quarantine)
        }

        // Read-only witnesses at the unredirected user location detect an
        // accidental fallback without planting or deleting anything there.
        #if canImport(AppKit) || canImport(UIKit)
        let appSupport = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
            ?? URL(fileURLWithPath: NSHomeDirectory()).appendingPathComponent("Library/Application Support")
        let userPool = NovelPoolSubmitter.applePoolDirectory(applicationSupport: appSupport)
        #else
        let dataHome = ProcessInfo.processInfo.environment["XDG_DATA_HOME"].flatMap { $0.isEmpty ? nil : $0 }
            ?? "\(NSHomeDirectory())/.local/share"
        let userPool = NovelPoolSubmitter.configuredPoolDirectory(
            configurationDirectory: NovelPoolSubmitter.unixConfigurationDirectory(
                dataHome: URL(fileURLWithPath: dataHome, isDirectory: true)))
        #endif
        let userRoot = userPool.deletingLastPathComponent()
        let userArtifact = userRoot.appendingPathComponent("WordClassTable.json")
        let userQuarantine = userPool.appendingPathComponent("quarantine", isDirectory: true)
        let userQuarantinedArtifact = userQuarantine.appendingPathComponent("WordClassTable.json")
        let userArtifactBefore = try? Data(contentsOf: userArtifact)
        let userQuarantinedBefore = try? Data(contentsOf: userQuarantinedArtifact)
        let userRootEntriesBefore = try? fm.contentsOfDirectory(atPath: userRoot.path).sorted()
        let userPoolEntriesBefore = try? fm.contentsOfDirectory(atPath: userPool.path).sorted()
        let userQuarantineEntriesBefore = try? fm.contentsOfDirectory(atPath: userQuarantine.path).sorted()

        let bundled = try #require(WordClassTable.loadBundled())
        let marker = "isolatedquarantinemarker"
        try #require(bundled.tableVersion != staleVersion)
        try #require(!bundled.nouns.contains(marker))
        try plantArtifact(
            at: artifact,
            version: staleVersion,
            nouns: bundled.nouns + [marker],
            verbs: bundled.verbs
        )
        let staleBytes = try Data(contentsOf: artifact)

        // This loader resolves the artifact and quarantine itself and returns
        // a value; it does not publish a snapshot to WordClassTableCache.
        let loaded = try #require(WordClassTable.loadWithPrecedence())
        #expect(loaded.tableVersion == bundled.tableVersion)
        #expect(!loaded.nouns.contains(marker))
        let reseeded = try #require(loadTable(at: artifact))
        #expect(reseeded.tableVersion == bundled.tableVersion)
        #expect(reseeded.nouns == bundled.nouns)
        #expect(reseeded.verbs == bundled.verbs)
        let quarantined = try #require(loadTable(at: quarantinedArtifact))
        #expect(quarantined.tableVersion == staleVersion)
        #expect(quarantined.nouns.contains(marker))
        #expect(try Data(contentsOf: quarantinedArtifact) == staleBytes)
        #expect(try fm.contentsOfDirectory(atPath: quarantine.path) == ["WordClassTable.json"])

        #expect((try? Data(contentsOf: userArtifact)) == userArtifactBefore)
        #expect((try? Data(contentsOf: userQuarantinedArtifact)) == userQuarantinedBefore)
        #expect((try? fm.contentsOfDirectory(atPath: userRoot.path).sorted()) == userRootEntriesBefore)
        #expect((try? fm.contentsOfDirectory(atPath: userPool.path).sorted()) == userPoolEntriesBefore)
        #expect((try? fm.contentsOfDirectory(atPath: userQuarantine.path).sorted()) == userQuarantineEntriesBefore)
        #expect(ProcessInfo.processInfo.environment["LATTICE_POOL_DIR"] == configuredPool)
    }

    // MARK: - 8. S-25 load path: an absent artifact writes nothing (T5)

    @Test("S-25 load path: an absent artifact on the load path writes nothing and creates no quarantine")
    func absentArtifactOnLoadPathWritesNothing() throws {
        // S-25 no-op: the reconcile does nothing when the artifact is absent. The
        // load falls back to the bundled table and leaves the artifact directory
        // untouched: no artifact file, no pool directory, no quarantine directory.
        try withIsolatedLatticeDir { artifactURL in
            let artifactDir = artifactURL.deletingLastPathComponent()
            let quarantine = NovelPoolSubmitter.poolDirectory().appendingPathComponent("quarantine")
            #expect(!FileManager.default.fileExists(atPath: artifactURL.path),
                    "precondition: no writable artifact at the redirected path")

            let bundled = try #require(WordClassTable.loadBundled(), "bundled WordClassTable must load")
            let loaded = try #require(WordClassTable.loadWithPrecedence(), "loadWithPrecedence must return a table")
            #expect(loaded.tableVersion == bundled.tableVersion, "the load falls back to the bundled table")

            #expect(!FileManager.default.fileExists(atPath: artifactURL.path), "no artifact is written")
            #expect(!FileManager.default.fileExists(atPath: quarantine.path), "no quarantine directory is created")
            let entries = try FileManager.default.contentsOfDirectory(atPath: artifactDir.path)
            #expect(entries.isEmpty, "the load writes nothing into the temp directory, found \(entries)")
        }
    }
}
