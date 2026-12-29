// NovelPoolSubmitterTests.swift
//
// Tests for NovelPoolSubmitter — the real local-file pool submitter
// (cookbook §2.2, §2.3). Verifies the terminal-state contract:
//
//   accumulate >= POOL_SUBMIT_THRESHOLD novel tokens
//     → drain fires
//     → JSON file written to pool directory
//     → token data observable at endpoint
//
// These tests exercise the end-to-end path from NovelTokenCache (wired with
// the local-file submitter) through to durable on-disk presence of the
// PoolSubmission JSON payload. They do NOT require a network; they write to
// a temp directory that is cleaned up after each test.

import Foundation
import Testing
@testable import LatticeLib

// ─── Helpers ──────────────────────────────────────────────────────────────────

/// Returns a unique temp directory for this test run. Creates it and returns
/// the URL; caller is responsible for removing it.
private func makeTempDir(suffix: String) -> URL {
    let base = FileManager.default.temporaryDirectory
    let dir = base.appendingPathComponent(
        "lattice_pool_\(suffix)_\(Int(Date().timeIntervalSince1970 * 1_000_000))"
    )
    try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir
}

/// Counts JSON files in `dir`.
private func poolFileCount(in dir: URL) throws -> Int {
    try FileManager.default.contentsOfDirectory(
        at: dir,
        includingPropertiesForKeys: nil
    )
    .filter { $0.pathExtension == "json" }
    .count
}

/// Reads and decodes the first (and only expected) pool file in `dir`.
private func readFirstPoolSubmission(in dir: URL) throws -> PoolSubmission {
    let files = try FileManager.default.contentsOfDirectory(
        at: dir,
        includingPropertiesForKeys: nil
    ).filter { $0.pathExtension == "json" }
    guard let first = files.first else {
        throw NSError(
            domain: "NovelPoolSubmitterTests",
            code: 1,
            userInfo: [NSLocalizedDescriptionKey: "no pool JSON file found in \(dir.path)"]
        )
    }
    let data = try Data(contentsOf: first)
    return try JSONDecoder().decode(PoolSubmission.self, from: data)
}

// ─── Tests ────────────────────────────────────────────────────────────────────

@Suite("NovelPoolSubmitter (cookbook §2.2)")
struct NovelPoolSubmitterTests {

    // MARK: - make(poolDirectory:now:)

    @Test("drained file deserialises to correct PoolSubmission")
    func drainedFileDeserialisesCorrectly() throws {
        let dir = makeTempDir(suffix: "deser")
        defer { try? FileManager.default.removeItem(at: dir) }

        let cache = NovelTokenCache(
            tableVersion: "1.0.0",
            platform: "apple",
            taggerVersion: "15.0.0",
            submitter: NovelPoolSubmitter.make(poolDirectory: dir, now: { Date(timeIntervalSince1970: 0) })
        )
        for i in 0..<NovelTokenCache.poolSubmitThreshold {
            cache.record(token: "token\(i)", wordClass: .verb)
        }

        let sub = try readFirstPoolSubmission(in: dir)

        // Metadata matches what was stamped at init.
        #expect(sub.tableVersion == "1.0.0")
        #expect(sub.platform == "apple")
        #expect(sub.taggerVersion == "15.0.0")
        // All entries carry the VERB tag.
        #expect(sub.entries.count == NovelTokenCache.poolSubmitThreshold)
        #expect(sub.entries.allSatisfy { $0.tag == "VERB" })
        // First and last tokens are in submission order.
        #expect(sub.entries.first?.token == "token0")
        #expect(
            sub.entries.last?.token ==
                "token\(NovelTokenCache.poolSubmitThreshold - 1)"
        )
    }

    @Test("pool directory is created if it does not exist")
    func createsPoolDirectoryIfAbsent() throws {
        let base = makeTempDir(suffix: "mkdir_base")
        defer { try? FileManager.default.removeItem(at: base) }
        // Target a nested path that does not yet exist.
        let nested = base.appendingPathComponent("a/b/c", isDirectory: true)
        #expect(!FileManager.default.fileExists(atPath: nested.path),
                "precondition: nested path must not exist")

        let cache = NovelTokenCache(
            tableVersion: "1.0.0",
            platform: "apple",
            taggerVersion: "15.0.0",
            submitter: NovelPoolSubmitter.make(poolDirectory: nested, now: { Date(timeIntervalSince1970: 0) })
        )
        for i in 0..<NovelTokenCache.poolSubmitThreshold {
            cache.record(token: "mk\(i)", wordClass: .other)
        }

        var isDir: ObjCBool = false
        let exists = FileManager.default.fileExists(
            atPath: nested.path, isDirectory: &isDir
        )
        #expect(exists && isDir.boolValue, "nested pool directory must be created")
        let count = try poolFileCount(in: nested)
        #expect(count == 1, "one JSON file after mkdir+drain")
    }

    @Test("multiple drains produce multiple files")
    func multipleDrainsProduceMultipleFiles() throws {
        let dir = makeTempDir(suffix: "multi")
        defer { try? FileManager.default.removeItem(at: dir) }

        let cache = NovelTokenCache(
            tableVersion: "1.0.0",
            platform: "apple",
            taggerVersion: "15.0.0",
            submitter: NovelPoolSubmitter.make(poolDirectory: dir, now: { Date(timeIntervalSince1970: 0) })
        )
        // First batch.
        for i in 0..<NovelTokenCache.poolSubmitThreshold {
            cache.record(token: "batch1_\(i)", wordClass: .noun)
        }
        // Second batch.
        for i in 0..<NovelTokenCache.poolSubmitThreshold {
            cache.record(token: "batch2_\(i)", wordClass: .verb)
        }

        let count = try poolFileCount(in: dir)
        #expect(count == 2, "two drains must produce two JSON files")
    }

    // MARK: - Terminal-state force test

    @Test("force: accumulate >= threshold → drain → file observable at endpoint")
    func forceTerminalState() throws {
        // Accumulates exactly the threshold, drains, and checks the file at the pool endpoint.

        let dir = makeTempDir(suffix: "force")
        defer { try? FileManager.default.removeItem(at: dir) }

        let cache = NovelTokenCache(
            tableVersion: "1.0.0",
            platform: "apple",
            taggerVersion: "17.0",
            submitter: NovelPoolSubmitter.make(poolDirectory: dir, now: { Date(timeIntervalSince1970: 0) })
        )

        // Accumulate exactly 50 unique tokens.
        for i in 0..<NovelTokenCache.poolSubmitThreshold {
            cache.record(token: "forcetoken\(i)", wordClass: .noun)
        }

        // Terminal state:
        // a) cache is drained.
        #expect(cache.count == 0)

        // b) exactly one JSON file exists at the pool endpoint (the dir).
        let files = try FileManager.default.contentsOfDirectory(
            at: dir, includingPropertiesForKeys: nil
        ).filter { $0.pathExtension == "json" }
        #expect(files.count == 1, "one JSON file at pool endpoint")

        // c) file is valid JSON with correct token count and order.
        let data = try Data(contentsOf: files[0])
        let sub = try JSONDecoder().decode(PoolSubmission.self, from: data)
        #expect(sub.entries.count == NovelTokenCache.poolSubmitThreshold)
        #expect(sub.entries[0].token == "forcetoken0")
        #expect(sub.entries[NovelTokenCache.poolSubmitThreshold - 1].token
                == "forcetoken\(NovelTokenCache.poolSubmitThreshold - 1)")
        #expect(sub.tableVersion == "1.0.0")
    }

    // MARK: - writeSubmission (internal, via @testable)

    @Test("writeSubmission handles serialization of all WordClass tags")
    func writeSubmissionAllTags() throws {
        let dir = makeTempDir(suffix: "tags")
        defer { try? FileManager.default.removeItem(at: dir) }

        // Build a submission with one entry of each tag type.
        let sub = PoolSubmission(
            tableVersion: "1.0.0",
            platform: "apple",
            taggerVersion: "15.0.0",
            entries: [
                PoolEntry(token: "dog", tag: "NOUN"),
                PoolEntry(token: "run", tag: "VERB"),
                PoolEntry(token: "the", tag: "OTHER"),
            ]
        )
        NovelPoolSubmitter.writeSubmission(sub, to: dir, now: Date(timeIntervalSince1970: 0))

        let back = try readFirstPoolSubmission(in: dir)
        #expect(back.entries[0].tag == "NOUN")
        #expect(back.entries[1].tag == "VERB")
        #expect(back.entries[2].tag == "OTHER")
    }

    @Test("pool cap skips hidden entries")
    func poolCapSkipsHiddenEntries() throws {
        let dir = makeTempDir(suffix: "cap_hidden")
        defer { try? FileManager.default.removeItem(at: dir) }

        for i in 1...499 {
            let name = String(format: "pool_%013d_%08x.json", i, i)
            try Data().write(to: dir.appendingPathComponent(name))
        }
        try Data().write(to: dir.appendingPathComponent(".pool_0000000000000_00000000.json.tmp-1-0"))

        let sub = PoolSubmission(
            tableVersion: "1.0.0", platform: "apple", taggerVersion: "15.0.0",
            entries: [PoolEntry(token: "dog", tag: "NOUN")]
        )
        NovelPoolSubmitter.writeSubmission(sub, to: dir, now: Date(timeIntervalSince1970: 0))

        let files = try FileManager.default.contentsOfDirectory(at: dir, includingPropertiesForKeys: nil)
            .filter { $0.lastPathComponent.hasPrefix("pool_") && $0.lastPathComponent.hasSuffix(".json") }
        #expect(files.count == 500)
    }

    @Test("pool cap counts visible subdirectories")
    func poolCapCountsVisibleSubdirectories() throws {
        let dir = makeTempDir(suffix: "cap_subdir")
        defer { try? FileManager.default.removeItem(at: dir) }

        for i in 1...499 {
            let name = String(format: "pool_%013d_%08x.json", i, i)
            try Data().write(to: dir.appendingPathComponent(name))
        }
        try FileManager.default.createDirectory(
            at: dir.appendingPathComponent("archive", isDirectory: true),
            withIntermediateDirectories: false
        )

        let sub = PoolSubmission(
            tableVersion: "1.0.0", platform: "apple", taggerVersion: "15.0.0",
            entries: [PoolEntry(token: "dog", tag: "NOUN")]
        )
        NovelPoolSubmitter.writeSubmission(sub, to: dir, now: Date(timeIntervalSince1970: 0))

        let files = try FileManager.default.contentsOfDirectory(at: dir, includingPropertiesForKeys: nil)
            .filter { $0.lastPathComponent.hasPrefix("pool_") && $0.lastPathComponent.hasSuffix(".json") }
        #expect(files.count == 499)
    }
}

// ─── Pool directory pin (cross-port) ─────────────────────────────────────────

/// The pool directory rules, pinned as literals. Both ports must pin the same
/// two strings. A literal pin catches a rule change that
/// silently abandons the merged table; a test that recomputes the rule would
/// agree with whatever the rule became.
@Suite("Novel pool directory rules")
struct NovelPoolDirectoryPinTests {

    @Test("Apple: <Application Support>/com.mootx01.lattice/pool")
    func applePoolDirectoryIsTheLatticeSibling() {
        let support = URL(fileURLWithPath: "/probe/Library/Application Support", isDirectory: true)
        #expect(
            NovelPoolSubmitter.applePoolDirectory(applicationSupport: support).path
                == "/probe/Library/Application Support/com.mootx01.lattice/pool")
    }

    @Test("Base-directory platforms: <configuration>/lattice/pool")
    func configuredPoolDirectoryLivesInsideTheInstallFolder() {
        let configuration = URL(fileURLWithPath: "/probe/.local/share/mootx01", isDirectory: true)
        #expect(
            NovelPoolSubmitter.configuredPoolDirectory(configurationDirectory: configuration).path
                == "/probe/.local/share/mootx01/lattice/pool")
    }

    @Test("The non-Apple base directory is the identity's unix data folder")
    func unixConfigurationDirectoryUsesTheIdentityFolder() {
        let dataHome = URL(fileURLWithPath: "/probe/.local/share", isDirectory: true)
        #expect(
            NovelPoolSubmitter.unixConfigurationDirectory(dataHome: dataHome).path
                == "/probe/.local/share/mootx01")
    }

    @Test("The merged table sits beside the pool, not inside it")
    func tableArtifactIsThePoolSiblingUnderTheLatticeFolder() {
        let support = URL(fileURLWithPath: "/probe/Library/Application Support", isDirectory: true)
        let pool = NovelPoolSubmitter.applePoolDirectory(applicationSupport: support)
        #expect(
            pool.deletingLastPathComponent().appendingPathComponent("WordClassTable.json").path
                == "/probe/Library/Application Support/com.mootx01.lattice/WordClassTable.json")
    }
}

// ─── Pool file names (cross-port vectors) ─────────────────────────────────────

/// Pool file names are `pool_<epoch ms>_<8 lowercase hex>.json`.
///
/// - The epoch part is floor(now in seconds × 1000), clamped to
///   [0, 9999999999999]. It is always exactly 13 digits, so names sort in time
///   order. Pre-epoch clocks clamp to 0 and far-future clocks clamp to the
///   13-digit ceiling; the field never widens and never carries a sign.
/// - The hex part is random per write, so two writes with the same `now` land
///   in two files instead of overwriting one another.
///
/// The six vectors below are shared with the Rust port. The literal names are
/// the pin: a test that recomputed the rule would agree with whatever the rule
/// became.
@Suite("NovelPoolSubmitter pool file names (epoch-ms + random suffix)")
struct NovelPoolFileNameTests {

    /// Writes `writes` submissions through `NovelPoolSubmitter.make(poolDirectory:now:)`
    /// with the clock fixed at `date`. Returns the sorted names of the JSON files
    /// left in a fresh temp directory.
    private func namesAfterWrites(at date: Date, writes: Int, suffix: String) throws -> [String] {
        let dir = makeTempDir(suffix: suffix)
        defer { try? FileManager.default.removeItem(at: dir) }

        let submitter = NovelPoolSubmitter.make(poolDirectory: dir, now: { date })
        let submission = PoolSubmission(
            tableVersion: "1.0.0",
            platform: "apple",
            taggerVersion: "15.0.0",
            entries: [PoolEntry(token: "dog", tag: "NOUN")]
        )
        for _ in 0..<writes {
            submitter(submission)
        }
        return try FileManager.default.contentsOfDirectory(
            at: dir,
            includingPropertiesForKeys: nil
        )
        .filter { $0.pathExtension == "json" }
        .map { $0.lastPathComponent }
        .sorted()
    }

    // Vector 1: 1_700_000_000.5 s is exactly 1_700_000_000_500 ms, so no
    // rounding is involved.
    @Test("vector 1: now = 1_700_000_000.5 -> pool_1700000000500_<8 hex>.json")
    func poolNameFractionalSecond() throws {
        let names = try namesAfterWrites(
            at: Date(timeIntervalSince1970: 1_700_000_000.5),
            writes: 1,
            suffix: "name_v1"
        )
        #expect(names.count == 1, "exactly one file must be written, got \(names)")
        let pattern = /^pool_1700000000500_[0-9a-f]{8}\.json$/
        #expect(names.first?.wholeMatch(of: pattern) != nil,
                "name must match pool_1700000000500_<8 lowercase hex>.json, got \(names)")
    }

    // Vector 2: whole second, 13-digit zero padding on the left.
    @Test("vector 2: now = 1.0 -> pool_0000000001000_<8 hex>.json")
    func poolNameWholeSecondIsZeroPadded() throws {
        let names = try namesAfterWrites(
            at: Date(timeIntervalSince1970: 1.0),
            writes: 1,
            suffix: "name_v2"
        )
        #expect(names.count == 1, "exactly one file must be written, got \(names)")
        let pattern = /^pool_0000000001000_[0-9a-f]{8}\.json$/
        #expect(names.first?.wholeMatch(of: pattern) != nil,
                "name must match pool_0000000001000_<8 lowercase hex>.json, got \(names)")
    }

    // Vector 3: a pre-epoch clock (floor(-1000 ms) = -1000) clamps to the floor
    // of the field, so the name carries no sign.
    @Test("vector 3: now = -1.0 (pre-epoch) -> pool_0000000000000_<8 hex>.json")
    func poolNamePreEpochClampsToZero() throws {
        let names = try namesAfterWrites(
            at: Date(timeIntervalSince1970: -1.0),
            writes: 1,
            suffix: "name_v3"
        )
        #expect(names.count == 1, "exactly one file must be written, got \(names)")
        let pattern = /^pool_0000000000000_[0-9a-f]{8}\.json$/
        #expect(names.first?.wholeMatch(of: pattern) != nil,
                "name must match pool_0000000000000_<8 lowercase hex>.json, got \(names)")
    }

    // Vector 4: 2e13 ms would need 14 digits, so it clamps to the 13-digit
    // ceiling 9999999999999. The field never grows past 13 digits.
    @Test("vector 4: now = 20_000_000_000 (beyond 13 digits) -> pool_9999999999999_<8 hex>.json")
    func poolNameFarFutureClampsToCeiling() throws {
        let names = try namesAfterWrites(
            at: Date(timeIntervalSince1970: 20_000_000_000),
            writes: 1,
            suffix: "name_v4"
        )
        #expect(names.count == 1, "exactly one file must be written, got \(names)")
        let pattern = /^pool_9999999999999_[0-9a-f]{8}\.json$/
        #expect(names.first?.wholeMatch(of: pattern) != nil,
                "name must match pool_9999999999999_<8 lowercase hex>.json, got \(names)")
    }

    // Vector 5: the random suffix is what keeps two same-millisecond writes
    // from colliding. The collision odds are 1 in 2^32 per pair.
    @Test("vector 5: two writes at the same now -> two distinct pool_<13 digits>_<8 hex>.json files")
    func poolNameSameNowTwiceIsDistinct() throws {
        let names = try namesAfterWrites(
            at: Date(timeIntervalSince1970: 1_700_000_000.5),
            writes: 2,
            suffix: "name_v5"
        )
        #expect(names.count == 2, "two writes must leave two files, got \(names)")
        let pattern = /^pool_[0-9]{13}_[0-9a-f]{8}\.json$/
        let allMatch = names.allSatisfy { $0.wholeMatch(of: pattern) != nil }
        #expect(allMatch, "every name must match pool_<13 digits>_<8 lowercase hex>.json, got \(names)")
        #expect(Set(names).count == names.count, "the two names must differ, got \(names)")
    }

    // Vector 6: discard the sub-millisecond fraction instead of rounding up.
    @Test("vector 6: now = 1.0009 -> pool_0000000001000_<8 hex>.json")
    func poolNameSubMillisecondFractionFloors() throws {
        let names = try namesAfterWrites(
            at: Date(timeIntervalSince1970: 1.0009),
            writes: 1,
            suffix: "name_v6"
        )
        #expect(names.count == 1, "exactly one file must be written, got \(names)")
        let pattern = /^pool_0000000001000_[0-9a-f]{8}\.json$/
        #expect(names.first?.wholeMatch(of: pattern) != nil,
                "name must match pool_0000000001000_<8 lowercase hex>.json, got \(names)")
    }
}
