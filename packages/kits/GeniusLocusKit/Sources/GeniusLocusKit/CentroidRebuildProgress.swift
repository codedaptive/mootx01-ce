// CentroidRebuildProgress.swift
//
// A container-centroid rebuild's progress report; its observer is in
// CentroidRebuildProgressObserver.swift.

import ConvergenceKit
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import LatticeLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateML
import SubstrateTypes
import SynapseKit

/// One progress report from a full container-centroid rebuild
/// (`rebuildAllContainerCentroidLanes`): sources folded of the estate's total.
/// Reported every 10,000 sources and once at the end.
public struct CentroidRebuildProgress: Sendable, Equatable {
    public let done: Int
    public let total: Int
    public init(done: Int, total: Int) { self.done = done; self.total = total }
}
