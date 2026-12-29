// InstallerError.swift
//
// The errors raised while wiring a client's MCP config.

import Foundation

/// Errors raised while wiring a client's MCP config.
public enum InstallerError: Error, CustomStringConvertible {
    /// An existing config file could not be safely modified — it has content
    /// but is not in the format the chosen merge path expects, so overwriting
    /// it would destroy the user's configuration.
    case malformedConfig(path: String, detail: String)
    /// The client's config is in a format the installer cannot merge
    /// without corrupting it. Refused rather than clobbered.
    case unsupportedConfigFormat(format: String, client: String, path: String)

    public var description: String {
        switch self {
        case let .malformedConfig(path, detail):
            return "Refusing to modify \(path): \(detail)"
        case let .unsupportedConfigFormat(format, client, path):
            return "Cannot wire \(client): config format .\(format) at \(path) is not supported by the installer yet (writing it would corrupt the file)."
        }
    }
}
