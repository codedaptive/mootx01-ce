// ChronicleImportSummary.swift
//
// Codex-native memory: counts from one Chronicle import.

import Foundation

public struct ChronicleImportSummary: Equatable, Sendable {
    public var imported = 0
    public var duplicates = 0
    public var failed = 0
    public init() {}
}
