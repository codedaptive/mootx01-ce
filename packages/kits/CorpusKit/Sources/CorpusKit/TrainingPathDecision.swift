// TrainingPathDecision.swift
// The reason-carrying outcome of one training pass per modelID.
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

// MARK: - Training path decision seam (module-level; shared by CorpusContentEngine and Corpus)

/// The reason-carrying outcome of a training pass, recorded per modelID.
/// Both `CorpusContentEngine.trainTrainableSlots` (attached mode) and
/// `Corpus.reindex` (standalone mode) record one of these per trainable slot.
///
/// Conforms to Equatable so tests can assert on the outcome's structure.
public enum TrainingPathDecision: Equatable, Sendable {
    /// Counts path succeeded: the persisted counts row was fully restored;
    /// the pending delta (attached) or population (standalone) was empty —
    /// no corpus text was paged.
    case countsRestore
    /// Counts path succeeded: `folded` non-subsumed reference rows were
    /// delta-folded into the restored counts — `folded` bodies were paged.
    case countsDeltaFold(folded: Int)
    /// Corpus path ran; `reason` names why the counts path was not taken.
    case corpus(CorpusPathReason)
}
