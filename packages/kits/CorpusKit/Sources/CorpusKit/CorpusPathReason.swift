// CorpusPathReason.swift
// Why a training pass fell back to the full corpus re-tokenize path.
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

/// Reason a training pass fell back to the full corpus re-tokenize path.
public enum CorpusPathReason: Equatable, Sendable {
    /// No persisted basis row exists for this provider key, or the slot is
    /// untrained — a from-scratch training on the corpus path, forced or not.
    case firstTrain
    /// Restore miss on an established basis: the counts row for this provider
    /// key is absent, holds the empty invalidation sentinel, or carries a
    /// counts frame of another codec version. The counts cannot be restored,
    /// so the slot retrains from the corpus, forced or not.
    case noCountsRow
    /// `finalizeFromCounts()` returned false — the provider cannot derive its
    /// basis from counts alone (LSA). Corpus re-tokenization is required.
    case notCountsCapable
    /// The pending delta is non-empty but `countsDeltaFoldSafe` is false (RI).
    /// RI is restore-only; a non-empty delta forces the corpus path.
    case deltaNotFoldSafe
    /// The provider's accumulation is order-sensitive and the maintained counts'
    /// fold-order provenance cannot be proven equal to the canonical training
    /// order (standalone RI: live counts fold in ingest-arrival order;
    /// from-scratch trains in active-chunk order).
    case foldOrderProvenanceUnknown
    /// Population mismatch: the frozen base count plus pending deltas does not
    /// equal the current active-ID count (attached), or the live doc count does
    /// not match the active-chunk count (standalone). Full corpus retrain required.
    case populationMismatch
    /// A non-subsumed pending reference's contentID resolved to nil from the source.
    /// Corpus-path publication replaces references with subsumed markers for trained
    /// content and non-subsumed sentinels for listed IDs that remain unresolved.
    case pendingUnresolvable
}
