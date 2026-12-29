// BotLinkTransportError.swift
//
// Transport-layer failures of the botlink HTTP and stdio wiring.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

/// Transport-layer failures surfaced by the real HTTP/stdio wiring. The
/// engine shapes these into `{"ok":false,"error":…}` with exit 1.
enum BotLinkTransportError: Error, CustomStringConvertible {
    /// The daemon answered with a non-2xx HTTP status.
    case httpStatus(Int)
    /// The daemon's response body was not a JSON object.
    case nonJSONResponse
    /// `Bundle.main.executableURL` could not be resolved to an absolute
    /// path for the serve subprocess.
    case cannotResolveBinary

    var description: String {
        switch self {
        case .httpStatus(let code): return "daemon returned HTTP \(code)"
        case .nonJSONResponse: return "daemon returned non-JSON response"
        case .cannotResolveBinary:
            return "cannot resolve absolute executable path for subprocess"
        }
    }
}
