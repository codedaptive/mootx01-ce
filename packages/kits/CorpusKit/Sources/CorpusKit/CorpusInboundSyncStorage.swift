// CorpusInboundSyncStorage.swift
//
// CorpusKit's inbound sync seam for the standalone corpus (S-211, S-217,
// S-218): a `Storage` wrapper that applies CorpusKit's rules to the rows a
// peer sends, on every sync-tagged write (`insertSync` / `upsertSync` /
// `deleteSync`, on the storage and inside its transactions), and forwards
// everything else unchanged. The rules hold whichever of `insertSync` and
// `upsertSync` the engine calls.
//
// The rules:
// 1. `chunks` insert or upsert, in this order:
//    a. Id form: a row whose `id` is not a key is refused with
//       `StorageError.constraintViolation` before anything is read or
//       written. A key is a typed UUID or its canonical 36-character
//       hyphenated text in any mix of upper and lower case; a braced, simple
//       or `urn:uuid:` id, or an absent or other-typed one, is not.
//       Forwarded, such an id would be stored in `chunks.id` and make every
//       later read of it throw `corruptStoredValue`.
//    b. Lifecycle: each recorded engine must be durably initialized and
//       registered on the wrapped storage instance. Unresolved intent,
//       unreadable state or a missing registration fails operationally,
//       even for a held key. The lifecycle read uses the actual transaction.
//    c. Write-once (S-217, defence in depth): when a row with the sent key
//       is already held, the write is a no-op and returns normally; no column
//       changes. This also absorbs the `{id}`-only update a peer's local scrub
//       ships.
//    d. Source: a row whose `source_id` is missing or not text is refused with
//       `StorageError.constraintViolation` before anything is written.
//    e. Erasure (S-211 item 2, S-218 items 2 and 4): when `corpus_erasures`
//       holds a row for the sent `source_id` and the chunk's (physical_time,
//       logical_count, node_id) is at or before the erasure stamp, the row is
//       written with `text` "" and `content_hash` NULL, every other column as
//       received. A chunk whose stamp columns cannot be read is treated as
//       covered, so erasure wins when coverage cannot be decided.
//    f. Otherwise the row is written as received.
//    Rules e and f write the `id` as the typed UUID, whichever accepted
//    spelling arrived, so storage holds one encoding of every key and the
//    typed key lookups (write-once here, the bounded scrub, the erasure
//    lookup) match it.
//    `corpus_metadata` is not touched by a chunk write: its held root stays
//    unchanged, even for a newer, uncovered chunk. `Corpus` open recomputes it.
// 2. `corpus_erasures` insert or upsert: a row whose `id` is not
//    `CorpusErasureStore.erasureUUID(for: source_id, stamp: ownStamp)` (typed, or its canonical
//    text in any mix of upper and lower case), or whose `source_id` or stamp
//    columns cannot be read, is refused with `StorageError.constraintViolation`
//    before anything is written. Otherwise the immutable fact is inserted if
//    absent, never updated. Every source fact contributes to the maximum frontier;
//    then every chunk covered by that frontier is scrubbed and its root recomputed
//    (`BundleStore.scrubCovered`), and the wrapped storage's estate chunk
//    clock is raised to at least the stored stamp
//    (`EstateHLCClock.raise(atLeast:)`), so a chunk this device stamps later
//    is after the erasure (the clock floor, S-218 item 4). Exact covered keys
//    are also dropped and fenced through recorded initialized engines in the
//    same transaction; unresolved initialization intent refuses operationally.
// 3. `corpus_erasures` delete: a no-op that returns 0 rows. The erasure is
//    never retracted.
// 4. Conflict target: a `chunks` or `corpus_erasures` `upsertSync` conflicts on
//    `id`, whatever `conflictColumns` the caller passes, so an upsert can
//    only ever reach the row its own key names. A target the caller picks
//    would let a row under a new key select another held row: on InMemory,
//    whose upsert matches by the named columns alone, `["source_id"]`
//    replaces a held chunk of the same source and `[]` replaces the first
//    held row of the table; on SQLite, `["source_id"]` fails, as no unique
//    index covers it. With the `id` target a new key is stored beside the
//    held rows and a held key is left to rules 1b, 1c and 2.
// 5. Table names: SQLite resolves a table name with ASCII letter case
//    folded, so a write naming `"CHUNKS"` or `"Corpus_Erasures"` reaches
//    `chunks` or `corpus_erasures`. On every sync-tagged write the seam
//    recognises the two names in any ASCII letter case, applies rules 1-4
//    exactly as to the lower-case names, and passes the backend the canonical
//    lower-case name; a `chunks` `deleteSync` in any case is forwarded under
//    `chunks`. Every other table name is forwarded as the caller sent it.
// Each rule's reads and writes run in one transaction: a direct call opens one
// on the wrapped storage, and a call inside this wrapper's `transaction` uses
// the block's.
//
// The scrub in rule 2 is a local update of `chunks` (no sync-tagged update
// exists), so the sync layer may queue it outbound; a peer's seam absorbs it
// under rule 1c after lifecycle validation (rule 1b).
//
// Missing required standalone tables fail closed when a rule reads them;
// lifecycle validation precedes the chunk and erasure lookups.
//
// CorpusKitSync.enable supplies this wrapper through the public composition
// primitive; no shipping standalone application composer invokes it. Tests drive
// normal initialization and real Federation delivery. Twin: Rust
// `CorpusInboundSyncStorage` (`rust/src/inbound_sync_storage/corpus_inbound_sync_storage.rs`).

import Foundation
import PersistenceKit
import SubstrateTypes

/// A `Storage` wrapper that applies CorpusKit's inbound sync rules (the
/// refusal of a chunk whose id is not a UUID or its canonical text, then
/// lifecycle validation before chunk write-once, the refusal of a chunk
/// without a text source, the erasure
/// scrub of a covered chunk, the refusal of a mis-keyed or unreadable
/// erasure row, immutable facts folded to the maximum frontier
/// with the chunk clock raised to it, no erasure delete, and an `id`
/// conflict target for every chunk and erasure upsert, whatever columns the
/// caller names) on every sync-tagged write, on the storage and inside its
/// transactions, and forwards everything else to the wrapped storage. The
/// rules hold whatever ASCII letter case the caller spells `chunks` or
/// `corpus_erasures` in, and the write reaches the backend under the
/// canonical lower-case name.
///
/// Obtained through `CorpusKitSync.inboundStorage(wrapping:)` and supplied by
/// `CorpusKitSync.enable`. No shipping standalone application composer invokes
/// that primitive; owned tests exercise its public engine paths.
public final class CorpusInboundSyncStorage: Storage, @unchecked Sendable {
    // @unchecked: the only stored property is immutable and Storage is Sendable.

    let base: any Storage

    /// Wrap `base`, the standalone corpus storage inbound rows land in.
    init(wrapping base: any Storage) {
        self.base = base
    }

    /// The wrapped storage's configuration.
    public var configuration: EstateConfiguration { base.configuration }

    /// The row store whose sync-tagged writes apply the inbound rules; a
    /// direct write opens its own transaction on the wrapped storage.
    public var rowStore: any RowStore {
        CorpusInboundRowStore(base: base.rowStore, owner: base, storage: base, transaction: nil)
    }

    /// Forwarded.
    public var blobStore: any BlobStore { base.blobStore }
    /// Forwarded.
    public var auditLog: any AuditLog { base.auditLog }
    /// Forwarded.
    public var observer: any StorageObserver { base.observer }

    /// Forwarded.
    public var datasetStore: any DatasetStore {
        get throws { try base.datasetStore }
    }

    /// Forwarded so the wrapped storage's answer is the one reported.
    public var encryptionPending: Bool { base.encryptionPending }
}
