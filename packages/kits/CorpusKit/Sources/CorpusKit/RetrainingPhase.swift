// RetrainingPhase.swift
//
// The `RetrainingPhase` enum: the phase a basis retrain reports progress in.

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

/// The phase a basis retrain is in when it reports progress. The raw value is the
/// wire spelling.
public enum RetrainingPhase: String, Sendable, Equatable {
    /// The trainable bases are being learned from every document; no vector
    /// rows are written.
    case training
    /// Every document is being re-embedded into the shadow generation.
    case reEmbedding = "re-embedding"
    /// The shadow generation is being published (one storage transaction).
    case publishing
}
