// SQLiteStorage+MergeShard.swift
//
// The public shard merge on SQLiteStorage (EXT-4); see SQLiteShard.swift.

import EstateEncryption
import Foundation
import PersistenceKit

extension SQLiteStorage {
    /// Merge a shard database into this estate in ONE pass: attach the shard
    /// (keyed with this estate's own full-database key — kit-internal), run the
    /// caller's copy statements inside one transaction, commit, detach. Copy
    /// statements reference the shard as `shard.<table>`, e.g.
    /// `INSERT OR REPLACE INTO iix_termfreqs SELECT ... FROM shard.iix_termfreqs ORDER BY term, item_id`.
    ///
    /// When the merge ends, on success or failure, it evicts every present-read
    /// entry in this storage's own cache. `copySQL` is raw SQL, so its affected
    /// tables are unknowable without parsing: the merge emits no `TableChange`
    /// and other observers are not notified.
    ///
    /// The merge is a write on the estate connection, so it goes through the
    /// foreign-write gate: while another task's transaction is open it waits
    /// for it to end instead of failing against it (PERSISTENCEKIT_SPEC B-2a).
    /// Inside the caller's own transaction it is refused before the connection
    /// is touched: the merge opens its own `BEGIN IMMEDIATE`, which cannot
    /// nest, and a shard attached inside an open transaction cannot be
    /// detached until that transaction ends, so it would stay attached and
    /// make every later merge fail.
    ///
    /// A `url` that is absent or a zero-length regular file, beside its
    /// `<url>.pre-encryption` aside, is refused with `backendError` carrying the
    /// R-93 guard text, before the ATTACH, and nothing is written
    /// (PERSISTENCEKIT_SPEC R-93). After a keyed ATTACH, an inactive cipher or
    /// failed cipher-status query refuses the merge with `backendError` before
    /// the transaction begins and detaches the shard.
    public func mergeShard(url: URL, copySQL: [String]) async throws {
        let caching = rowStore as? CachingRowStore
        do {
            let keyHex = try configuration.encryptionConfig.fullDatabaseKeyHex
            try await backend.gatedWrite { backend in
                try backend.mergeShard(url: url, copySQL: copySQL, keyHex: keyHex)
            }
            await caching?.invalidateAllPresent()
        } catch {
            await caching?.invalidateAllPresent()
            throw error
        }
    }
}
