import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

/// The seam's log: the counts of accepted facts a re-grade or an arrival
/// contests (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts), and
/// the S-3 and R-7 refusals, never with an id or
/// content. Category per the LocusKit logging convention.
let inboundSyncLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "LocusKit.InboundSync")
