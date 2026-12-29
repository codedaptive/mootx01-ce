// ToolName.swift
//
// A tool name, carried as its raw string.

import Foundation

public struct ToolName: Sendable, Hashable, Codable, RawRepresentable {
    public let rawValue: String
    public init(rawValue: String) { self.rawValue = rawValue }
}
