// RecallSignalLogTarget.swift
//
// The recall signal log (developer mode only); RecallSignalLog.swift's header
// gives the line schema.

#if MOOTX01_DEVELOPER
import Foundation
import MootProductIdentity
import OSLog

/// Where an estate's recall signal log goes: the file and the run id its
/// query headers carry.
struct RecallSignalLogTarget: Sendable, Equatable {
    let path: String
    let runID: String?
}
#endif
