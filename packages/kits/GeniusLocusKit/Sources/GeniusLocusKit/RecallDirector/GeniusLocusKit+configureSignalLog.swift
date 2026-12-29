// GeniusLocusKit+configureSignalLog.swift
//
// The recall signal log (developer mode only); RecallSignalLog.swift's header
// gives the line schema.

#if MOOTX01_DEVELOPER
import Foundation
import MootProductIdentity
import OSLog

extension GeniusLocusKit {
    /// Configure (or, with a `nil` or empty path, clear) the recall signal
    /// log for `handle`: the file the Ranker appends to on every scored
    /// recall and the run id (`config.json` `signal_log_run`) its query
    /// headers carry. The host reads both from the product settings
    /// (`config.json` `signal_log`).
    public func configureSignalLog(_ path: String?, runID: String? = nil, for handle: EstateHandle) {
        if let path, !path.isEmpty {
            signalLogByHandle[handle] = RecallSignalLogTarget(path: path, runID: runID)
        } else {
            signalLogByHandle.removeValue(forKey: handle)
        }
    }
}
#endif
