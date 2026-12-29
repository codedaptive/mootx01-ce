// ChronicleImportIndex.swift
//
// Codex-native memory: hashes of Chronicle files already imported.

import Foundation

public struct ChronicleImportIndex: Codable, Equatable, Sendable {
    public var hashes: [String: String]
    public init(hashes: [String: String] = [:]) { self.hashes = hashes }
}
