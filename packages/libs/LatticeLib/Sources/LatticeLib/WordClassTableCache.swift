// WordClassTableCache.swift
//
// LIVE ATOMIC SWAP (cookbook §1.3/§2.2)
// `WordClassTableCache` is the process-wide swappable holder of the
// current parsed table and its derived membership sets. The initial
// snapshot is loaded once via `loadWithPrecedence()`. After the
// PoolReducer merges novel tokens into the writable artifact, the
// running process adopts the new table IN-SESSION via
// `WordClassTableCache.swap(_:)` — a thread-safe atomic publish behind a
// lock, version-tracked, with no torn reads (a reader copies the whole
// immutable snapshot out under the lock, releases, then tests
// membership; the snapshot is never mutated in place). No process
// restart is required. Tagging stays deterministic given
// (input, table-version).

import Foundation

/// The process-wide, LIVE-SWAPPABLE holder of the current word-class
/// table snapshot (cookbook §1.3/§2.2).
///
/// SEED: the initial snapshot is resolved once via
/// `WordClassTable.loadWithPrecedence()`: the writable artifact is used only
/// when its `table_version` matches the bundled table's. On load, a decodable
/// stale artifact is quarantined and reseeded from bundled bytes without its
/// learned tokens; an absent or unusable artifact falls back to the bundled
/// pristine table.
///
/// LIVE ATOMIC SWAP: after `PoolReducer.reduce` merges novel tokens into
/// the writable artifact, the running process calls `swap(_:)` (or
/// `reloadFromPrecedence()`) to adopt the new table IN-SESSION — no
/// process restart. The swap is a single locked publish of a new
/// immutable `WordClassTableSnapshot` plus a version bump. Readers
/// (`current`, `nounSet`, `verbSet`, `table`) take the lock only long
/// enough to copy the snapshot reference out, then test membership
/// against the immutable snapshot outside the lock — no torn read, and
/// concurrent reads never block each other for longer than a reference
/// copy.
///
/// The accessors (`table`, `nounSet`, `verbSet`) let the tagger fast path
/// read the LIVE snapshot transparently. The swap API (`swap`,
/// `reloadFromPrecedence`, `version`) is public so the resident Autonomic
/// Governor can publish the live swap at its post-reduce safe point.
public enum WordClassTableCache {

    /// Guards the current snapshot and the version counter. A plain lock
    /// is sufficient: reads copy a class reference out and release; the
    /// publish replaces the whole reference. There is no read-modify-write
    /// on shared mutable state inside the critical section.
    nonisolated(unsafe) private static var lock = os_unfair_lock()

    /// The live snapshot. `nonisolated(unsafe)` because all access is
    /// serialised through `lock`; Swift cannot verify the lock discipline
    /// statically.
    nonisolated(unsafe) private static var snapshot =
        WordClassTableSnapshot(table: WordClassTable.loadWithPrecedence())

    /// Monotonic version counter, bumped on every successful swap. Starts
    /// at 0 for the seed snapshot. Exposed so callers/tests can observe
    /// that a live swap happened and so tagging determinism can be keyed
    /// on (input, table-version) — see `WordClassTagger`.
    nonisolated(unsafe) private static var versionCounter: UInt64 = 0

    /// The current immutable snapshot. Copies the reference out under the
    /// lock, then returns it; membership tests run on the returned
    /// snapshot outside the lock.
    static var current: WordClassTableSnapshot {
        os_unfair_lock_lock(&lock)
        let s = snapshot
        os_unfair_lock_unlock(&lock)
        return s
    }

    /// The current parsed table (live).
    static var table: WordClassTable? { current.table }

    /// Lowercased noun surface forms for constant-time membership (live).
    static var nounSet: Set<String> { current.nounSet }

    /// Lowercased verb surface forms for constant-time membership (live).
    static var verbSet: Set<String> { current.verbSet }

    /// The current live-swap version. 0 is the seed snapshot; each
    /// successful `swap`/`reloadFromPrecedence` increments it.
    public static var version: UInt64 {
        os_unfair_lock_lock(&lock)
        let v = versionCounter
        os_unfair_lock_unlock(&lock)
        return v
    }

    /// Atomically publish a new table snapshot IN-SESSION and bump the
    /// version. The running tagger adopts the new membership sets on its
    /// next `wordClass` call. Safe to call from the governor's post-reduce
    /// safe point while taggers read concurrently — readers either see the
    /// old whole snapshot or the new whole snapshot, never a mix.
    public static func swap(_ newTable: WordClassTable?) {
        let next = WordClassTableSnapshot(table: newTable)
        os_unfair_lock_lock(&lock)
        snapshot = next
        versionCounter &+= 1
        os_unfair_lock_unlock(&lock)
    }

    /// Re-resolve the table via `loadWithPrecedence()` (writable-first, using
    /// `NovelPoolSubmitter.tableArtifactURL()`) and publish it as the new live
    /// snapshot. Returns the new version. Use this when the reducer wrote to the
    /// default artifact path.
    @discardableResult
    public static func reloadFromPrecedence() -> UInt64 {
        swap(WordClassTable.loadWithPrecedence())
        return version
    }

    /// Re-resolve the table from a SPECIFIC writable artifact URL (writable-
    /// first, bundled fallback) and publish it as the new live snapshot. This is
    /// the canonical post-reduce swap when the caller drove the reduce into an
    /// explicit artifact path (e.g. the resident governor's configured
    /// `NovelPoolSubmitter.tableArtifactURL()`): re-resolving from that exact path picks up the
    /// just-merged tokens so the running tagger learns them in-session. Returns
    /// the new version. Falls back to the bundled table if the artifact is
    /// absent/malformed/relative (never publishes an empty table over a good one
    /// silently — a missing artifact yields the bundled pristine set).
    ///
    /// The leading absolute-path test is the same guard `loadWritable()` applies.
    /// This path decodes the caller's URL directly rather than going through
    /// `loadWritable()`, so without it the live in-session swap would still adopt
    /// a table from a CWD-relative path that the startup seed already refuses.
    @discardableResult
    public static func reload(fromArtifact artifactURL: URL) -> UInt64 {
        let resolved: WordClassTable?
        if artifactURL.path.hasPrefix("/"),
           FileManager.default.fileExists(atPath: artifactURL.path),
           let data = try? Data(contentsOf: artifactURL),
           let merged = try? JSONDecoder().decode(WordClassTable.self, from: data) {
            resolved = merged
        } else {
            resolved = WordClassTable.loadBundled()
        }
        swap(resolved)
        return version
    }
}
