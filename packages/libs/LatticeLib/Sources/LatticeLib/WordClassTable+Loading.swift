// WordClassTable+Loading.swift
//
// WRITABLE-ARTIFACT LOAD PRECEDENCE (cookbook §1.3/§2.2)
// The PoolReducer merges novel-token observations into a writable copy
// of the table at `NovelPoolSubmitter.tableArtifactURL()`.
// `WordClassTable.loadWithPrecedence()` checks that path first and uses
// the writable artifact only when its `table_version` matches the bundled
// table's. A decodable stale artifact is moved to the pool's `quarantine/`
// and reseeded from bundled bytes on load, without its learned tokens.
// An absent or unusable artifact falls back to the bundled pristine table.

import Foundation

extension WordClassTable {
    /// The shipping table version, pinned to the bundled resource regardless of live swaps.
    static let bundledTableVersion: String = loadBundled()?.tableVersion ?? ""

    /// Loads the table from the module's bundled resource at
    /// Resources/WordClassTable.json. Returns nil if the resource is
    /// missing or malformed; production code should treat that as a
    /// build error since the JSON ships with the kit.
    public static func loadBundled() -> WordClassTable? {
        guard let url = Bundle.module.url(
            forResource: "WordClassTable",
            withExtension: "json"
        ) else {
            return nil
        }
        guard let data = try? Data(contentsOf: url) else {
            return nil
        }
        return try? JSONDecoder().decode(
            WordClassTable.self,
            from: data
        )
    }

    /// Loads the writable artifact at `NovelPoolSubmitter.tableArtifactURL()`
    /// only when its `table_version` matches the bundled table's. On load, a
    /// decodable stale artifact is quarantined and reseeded from bundled bytes,
    /// without retaining its learned tokens. Returns nil if the file is absent,
    /// malformed, or cannot be reconciled. Callers fall back to `loadBundled()`.
    ///
    /// Prefer `loadWithPrecedence()` over calling this directly; it
    /// handles the fallback automatically and is the canonical load
    /// path for the `WordClassTableCache` holder.
    public static func loadWritable() -> WordClassTable? {
        let url = NovelPoolSubmitter.tableArtifactURL()
        // Fail closed on a relative artifact path. This table takes precedence over the
        // bundled one and seeds the process-global classifier, so a
        // CWD-relative path would let anyone who can influence the working
        // directory plant a WordClassTable.json and steer classification.
        guard url.path.hasPrefix("/") else {
            return nil
        }
        do {
            try PoolReducer.reconcileWritableArtifact(
                at: url,
                quarantineDirectory: NovelPoolSubmitter.poolDirectory()
                    .appendingPathComponent("quarantine", isDirectory: true)
            )
        } catch {
            return nil
        }
        guard let data = try? Data(contentsOf: url),
              let table = try? JSONDecoder().decode(WordClassTable.self, from: data),
              table.tableVersion == bundledTableVersion else {
            return nil
        }
        return table
    }

    /// Returns the best available table for this process, implementing
    /// writable-artifact load precedence (cookbook §1.3/§2.2):
    ///   1. Writable artifact at `tableArtifactURL()`, reconciled to the bundled
    ///      version if needed; learned tokens survive only a matching version.
    ///   2. Bundled pristine resource, if the artifact is absent or unusable.
    ///
    /// Used to seed the initial `WordClassTableCache` snapshot at
    /// process start, and again by the live-swap path to re-resolve the
    /// table after the reducer writes a merged artifact. This is the
    /// canonical load path — do not call `loadBundled` or `loadWritable`
    /// directly for cache population.
    ///
    /// A table written by the reducer during this process's lifetime is
    /// adopted IN-SESSION via `WordClassTableCache.swap(_:)` (live atomic
    /// swap, cookbook §1.3/§2.2); it is also picked up by the
    /// loadWithPrecedence seed on any future process start. Both paths
    /// resolve the same writable-first precedence.
    public static func loadWithPrecedence() -> WordClassTable? {
        // Reconcile before loading: only matching-version artifacts retain
        // learned tokens; mismatched artifacts become fresh bundled copies.
        if let merged = loadWritable() {
            return merged
        }
        // An absent or unusable artifact falls back to the bundled pristine table.
        return loadBundled()
    }
}
