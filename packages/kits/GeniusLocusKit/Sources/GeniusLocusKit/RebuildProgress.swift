// RebuildProgress.swift
//
// A basis retrain's progress report; its host observer is in RebuildProgressObserver.swift.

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

/// One progress report from a running basis retrain, as `moot_rebuild_status`
/// exposes it (`data.progress`). CorpusKit's report type, re-exported so the
/// host layers name one type.
public typealias RebuildProgress = CorpusRetrainingProgress
