// CorpusRetrainingProgress.swift
//
// The `CorpusRetrainingProgress` struct: one progress report from a basis retrain.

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

/// One progress report from a basis retrain (`reindex(now:budget:laneScope:progress:)`):
/// the phase, the model ids being retrained (comma-joined, in slot order), and
/// documents done of total. Reported once when training starts, once per
/// re-embed batch, and once before publish; never more often than once per
/// batch. A retrain on a large estate runs for hours, so this reports its progress
/// while it runs.
public struct CorpusRetrainingProgress: Sendable, Equatable {
    public let phase: RetrainingPhase
    public let modelID: String
    public let done: Int
    public let total: Int

    public init(phase: RetrainingPhase, modelID: String, done: Int, total: Int) {
        self.phase = phase
        self.modelID = modelID
        self.done = done
        self.total = total
    }
}
