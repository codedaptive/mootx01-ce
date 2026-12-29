// Mootx01StderrLogger.swift
//
// The logger behind the mootx01 module's `Logging.stderr`.

import AriaMCP

/// Writes one line to stderr per call: to the bound writer, else through
/// AriaMcpKit's logger.
struct Mootx01StderrLogger: Sendable {
    func log(_ message: String) {
        Mootx01Output.standardError(message + "\n") {
            AriaMCP.Logging.stderr.log(message)
            return true
        }
    }
}
