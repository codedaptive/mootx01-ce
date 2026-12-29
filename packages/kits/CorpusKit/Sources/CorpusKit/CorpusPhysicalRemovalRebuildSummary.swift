// CorpusPhysicalRemovalRebuildSummary.swift
//
// The `CorpusPhysicalRemovalRebuildSummary` struct (SPI `EstateMaintenance`).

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

/// Count summary returned by `CorpusContentEngine.rebuildAfterPhysicalRemoval`.
@_spi(EstateMaintenance)
public struct CorpusPhysicalRemovalRebuildSummary: Sendable, Equatable {
    public let activeChunkCount: Int
    public let indexedChunkCount: Int

    public init(activeChunkCount: Int, indexedChunkCount: Int) {
        self.activeChunkCount = activeChunkCount
        self.indexedChunkCount = indexedChunkCount
    }
}
