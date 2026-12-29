// RebuildProgressBox.swift
//
// One estate's rebuild progress behind a lock.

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

/// One estate's rebuild progress: the latest report and the host observer,
/// behind a lock so the retrain records from its own executor in order.
final class RebuildProgressBox: @unchecked Sendable {
    private let lock = NSLock()
    private var latestValue: RebuildProgress?
    private var observerValue: RebuildProgressObserver?

    var latest: RebuildProgress? { lock.lock(); defer { lock.unlock() }; return latestValue }
    var observer: RebuildProgressObserver? {
        get { lock.lock(); defer { lock.unlock() }; return observerValue }
        set { lock.lock(); observerValue = newValue; lock.unlock() }
    }
    /// Store the report, then notify the observer outside the lock.
    func record(_ progress: RebuildProgress) {
        lock.lock(); latestValue = progress; let observer = observerValue; lock.unlock()
        observer?(progress)
    }
    func clearLatest() { lock.lock(); latestValue = nil; lock.unlock() }
}
