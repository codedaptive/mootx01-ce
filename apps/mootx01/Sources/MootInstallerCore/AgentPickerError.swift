// AgentPickerError.swift
//
// The errors AgentPicker throws.

import Foundation

/// Errors from AgentPicker operations.
public enum AgentPickerError: Error, CustomStringConvertible {
    case unknownClient(String)

    public var description: String {
        switch self {
        case .unknownClient(let id):
            let known = MCPClients.supported.map { $0.id }.joined(separator: ", ")
            return "unknown client id '\(id)'. Known clients: \(known)"
        }
    }
}
