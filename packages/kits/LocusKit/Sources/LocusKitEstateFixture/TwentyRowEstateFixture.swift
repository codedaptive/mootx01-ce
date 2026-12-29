// TwentyRowEstateFixture.swift
//
// A disposable twenty-drawer PLAINTEXT estate for tests that need a real
// on-disk estate: the at-rest encryption tests and the provenance-gate
// parity tests.
//
// WHY THIS EXISTS
// Tests never run against the production estate. That file holds roughly
// 98,000 memories and cannot be replaced. The encryption paths exercise
// migration, atomic swap, and Trash, the exact operations whose bugs cost
// someone their memories. Twenty generated rows carry every property those
// tests assert on, at a size that makes a full count comparison cheap.
//
// WHY THE ROW COUNT IS SMALL BUT THE SHAPE IS NOT
// Consumers assert on structure, not volume: one anchor drawer at each of the
// four sensitivity tiers (so a gate can be proven to admit and refuse), facts
// with provenance back to specific drawers (so a migration can be shown to
// preserve the KG), and tunnels (so edge preservation is checkable). Sixteen
// filler rows spread across wings and rooms give the node tree something real
// to resolve.
//
// DETERMINISM CONTRACT
// Drawer ids are derived from stable labels, not random UUIDs, so a consumer can
// name a row across runs. Content strings are fixed. Drawer/fact/tunnel `filedAt`
// and capture-created wing/room `createdAt` use `fixedFactInstant`, and so do
// both opens (the manifest `created_at` / `last_modified` and the clock seed).
// Generated estate identities vary per run, and with them the HLC node ids, so
// whole-file bytes are not deterministic. Assert counts and row ids against the
// returned `Manifest` rather than hardcoded numbers; it carries the counts and ids
// by tier.

import Foundation
import MootProductIdentity
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

/// Generator for the twenty-row plaintext estate fixture.
public enum TwentyRowEstateFixture {

    // MARK: - Production-path guard

    /// The real configuration directory this fixture must never touch: the
    /// product's Application Support folder, where the estate catalog and the
    /// default database location live. The folder name is
    /// `MootProductIdentity.Storage.applicationSupportFolder`, the one
    /// spelling the product has; LocusKit takes the identity library as a
    /// dependency (a constants-only leaf below every kit, so no layering
    /// inverts). No environment value moves it.
    public static func productionDataDirectory(
        homeDirectory: URL = FileManager.default.homeDirectoryForCurrentUser
    ) -> URL {
        return homeDirectory
            .appendingPathComponent("Library", isDirectory: true)
            .appendingPathComponent("Application Support", isDirectory: true)
            .appendingPathComponent(MootProductIdentity.Storage.applicationSupportFolder, isDirectory: true)
            .standardizedFileURL
    }

    /// Throws if `target` resolves inside the real data directory.
    ///
    /// The constraint is enforced here, in the generator, rather than left to each
    /// caller to remember. Comparison is on standardized paths with a trailing
    /// separator, so `/…/com.mootx01.ce2` is not treated as inside
    /// `/…/com.mootx01.ce`. Symlinks are resolved first so a link into the data
    /// directory cannot smuggle a write past the check.
    public static func assertNotProductionPath(
        _ target: URL,
        homeDirectory: URL = FileManager.default.homeDirectoryForCurrentUser
    ) throws {
        let dataDirectory = productionDataDirectory(homeDirectory: homeDirectory)

        // resolvingSymlinksInPath() on a not-yet-existing file still resolves
        // the existing parent components, which is the part that matters: a
        // symlinked parent directory is the realistic way to land inside the
        // real data directory without naming it.
        let resolvedTarget = target.standardizedFileURL.resolvingSymlinksInPath()
        let resolvedDataDir = dataDirectory.resolvingSymlinksInPath()

        for candidateDir in Set([dataDirectory.path, resolvedDataDir.path]) {
            let dirWithSeparator = candidateDir.hasSuffix("/") ? candidateDir : candidateDir + "/"
            for candidateTarget in Set([target.standardizedFileURL.path, resolvedTarget.path]) {
                if candidateTarget == candidateDir || candidateTarget.hasPrefix(dirWithSeparator) {
                    throw FixtureError.refusesProductionPath(
                        target: target, dataDirectory: dataDirectory)
                }
            }
        }
    }

    // MARK: - Plaintext header detection

    /// The plaintext SQLite file magic: ASCII "SQLite format 3" plus the
    /// terminating zero byte. A SQLCipher database encrypts page 1 including
    /// this header, so its first 16 bytes are ciphertext and never match.
    public static let plaintextSQLiteMagic: [UInt8] =
        Array("SQLite format 3".utf8) + [0x00]

    /// True when the first 16 bytes of `url` are the plaintext SQLite magic.
    /// Reads bytes directly and never opens a SQLite connection, so it is safe
    /// to call on a file the caller has no key for.
    public static func hasPlaintextSQLiteHeader(at url: URL) throws -> Bool {
        guard let handle = FileHandle(forReadingAtPath: url.path) else { return false }
        defer { try? handle.close() }
        let head = try handle.read(upToCount: plaintextSQLiteMagic.count) ?? Data()
        return Array(head) == plaintextSQLiteMagic
    }

    // MARK: - Shape

    /// Wing display names. Three, per the fixture contract.
    public static let wings = ["fixture-alpha", "fixture-beta", "fixture-gamma"]

    /// Room display names. Five, which satisfies "at least 4".
    public static let rooms = [
        "notes", "decisions", "sensitive", "archive", "scratch",
    ]
}
