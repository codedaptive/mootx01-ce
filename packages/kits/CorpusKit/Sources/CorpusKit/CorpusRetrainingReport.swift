// CorpusRetrainingReport.swift
//
// The `CorpusRetrainingReport` struct: the models a basis retrain completed and skipped.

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

public struct CorpusRetrainingReport: Sendable, Equatable {
    public let completedModelIDs: [String]
    public let skippedModelIDs: [String: RetrainingSkipReason]

    public init(
        completedModelIDs: [String], skippedModelIDs: [String: RetrainingSkipReason] = [:]
    ) {
        self.completedModelIDs = completedModelIDs
        self.skippedModelIDs = skippedModelIDs
    }
}
