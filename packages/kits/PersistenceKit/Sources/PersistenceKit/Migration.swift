// Migration.swift
//
// One hop of a schema migration ladder.

import Foundation

public struct Migration: Sendable {
    public let fromVersion: Int
    public let toVersion: Int
    public let operations: [SchemaOperation]

    public init(fromVersion: Int, toVersion: Int, operations: [SchemaOperation]) {
        self.fromVersion = fromVersion
        self.toVersion = toVersion
        self.operations = operations
    }
}
