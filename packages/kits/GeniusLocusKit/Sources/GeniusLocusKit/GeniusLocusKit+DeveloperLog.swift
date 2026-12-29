// GeniusLocusKit+DeveloperLog.swift
//
// The developer signal log's path and run id per estate.
// Part of the GeniusLocusKit actor; its stored state is in GeniusLocusKit.swift.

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

extension GeniusLocusKit {

    /// The developer signal log path for `handle` and the request's door:
    /// the configured path in a developer build (door-prefixed for every
    /// door but `memory_search`, `RecallSignalLog.doorPath`), `nil` when
    /// none is configured and always `nil` in a shipping build, where
    /// nothing can configure one.
    func developerLogPath(for handle: EstateHandle, door: String?) -> String? {
        #if MOOTX01_DEVELOPER
        return signalLogByHandle[handle].map { RecallSignalLog.doorPath($0.path, door: door) }
        #else
        _ = door
        return nil
        #endif
    }
    /// The run id the developer signal log's query header carries for
    /// `handle` (the harness's join key with its answer file), `nil` when
    /// none was configured or outside a developer build.
    func developerLogRunID(for handle: EstateHandle) -> String? {
        #if MOOTX01_DEVELOPER
        return signalLogByHandle[handle]?.runID
        #else
        return nil
        #endif
    }
}
