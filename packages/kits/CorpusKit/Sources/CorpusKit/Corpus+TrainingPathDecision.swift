// Corpus+TrainingPathDecision.swift
//
// The `_trainingPathDecision(for:)` test seam.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

extension Corpus {
    /// Read the training decision recorded for `modelID` during the most recent
    /// `reindex` pass. Returns nil for non-trainable slots. Test seam.
    public func _trainingPathDecision(for modelID: String) -> TrainingPathDecision? {
        _trainingPathDecisions[modelID]
    }
}
