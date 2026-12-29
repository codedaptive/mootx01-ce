// GLKLog.swift
//
// The kit's loggers, one per category. `os.Logger` is Sendable with no mutable
// state, so one instance per category serves every file of the GeniusLocusKit
// target, and no file in that target builds its own.
// Every logger uses the subsystem `MootProductIdentity.Logging.subsystem`; the
// category string is what a Console filter matches.

import MootProductIdentity
import os

package enum GLKLog {
    package static let kit = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "GeniusLocusKit")
    static let keyDisposal = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "GeniusLocusKit.KeyDisposal")
    static let merkleComposition = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "GeniusLocusKit.MerkleComposition")
    static let unifiedAuditLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "GeniusLocusKit.UnifiedAuditLog")
    static let substrateNodeTopologyProvider = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "GeniusLocusKit.SubstrateNodeTopologyProvider")
    static let trainingDaemon = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "TrainingDaemon")
    static let standingSignalScheduler = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "StandingSignalScheduler")
}
