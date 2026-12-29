// IsolationLevel.swift
//
// Transaction isolation levels for the PersistenceKit storage surface.

import Foundation

public enum IsolationLevel: Sendable {
    case readCommitted
    case repeatableRead
    case serializable
}
