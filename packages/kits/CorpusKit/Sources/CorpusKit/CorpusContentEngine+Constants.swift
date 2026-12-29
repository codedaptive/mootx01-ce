// CorpusContentEngine+Constants.swift
// Layout version, claims consumer, claimed lanes, the feed-cursor row and the batch sizes.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    /// The engine/index layout version stamped into `corpus_index_state`.
    /// Bump when the derived layout changes incompatibly.
    /// Current layout: per-provider coverage rows; attached-mode binary rows are written
    /// for the default slot only.
    public static let indexVersion: Int64 = 2

    /// The consumer name this engine claims representations under.
    public static let claimsConsumer = "corpus"

    /// The vector lanes this engine writes, claims and deletes per slot:
    /// lane 0 is the 256-bit engram row; lane 1 is the whole-record float row.
    /// Which of them a slot claims is one rule, `desiredClaims`: lane 0 for every slot in
    /// standalone mode but only the default slot in attached mode, and lane 1 only for a
    /// slot that holds it or has no coverage yet. Reconcile and every indexing writer
    /// register that set, and the writers write a slot's float row only when the set
    /// holds its lane-1 key, so a lane-1 claim released on a populated estate stays
    /// released and gets no new rows (CORPUSKIT_SPEC I-21).
    static let claimedLanes: [Int] = [0, 1]

    /// Reserved checkpoint row recording the last APPLIED feed cursor —
    /// the lane-level cursor a remove records (a removed ID has no
    /// per-content checkpoint row to carry it). The reserved ID starts
    /// with the key separator, which no validated content ID can.
    static let feedCursorRowID = "\u{1F}feed"

    /// Records per chunk of the whole-estate re-embed (`reindex`): one chunk
    /// is embedded in parallel, then written `writeTransactionRecords`
    /// records per commit. Large enough that per-chunk bookkeeping cost
    /// vanishes against the work itself; small enough that a chunk's prepared
    /// rows stay bounded in memory (a record's RI float row is about 8 KB, so
    /// 20,000 records hold roughly 160 MB). A crash loses at most the open
    /// slice, and the records it held keep their old checkpoint and coverage
    /// and are redone.
    static let defaultReembedChunkSize = 20_000

    /// Records one durable write of a whole-content batch commits together
    /// (`indexWholeContentBatch`). At about 10 KB of WAL per record (measured
    /// on a re-embed at 100,000 drawers) a slice is about 20 MB, so one commit
    /// stays well under the bulk-write bound a re-embed runs in, and the log
    /// never holds a whole 20,000-record chunk that no checkpoint can fold
    /// before it commits.
    static let writeTransactionRecords = 2_000
}
