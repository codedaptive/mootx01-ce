// CodexPriorSetting.swift
//
// Codex-native memory: one native setting as it was before enable.

import Foundation

public struct CodexPriorSetting: Codable, Equatable, Sendable {
    public var existed: Bool
    public var rawValue: String?

    public init(existed: Bool, rawValue: String?) {
        self.existed = existed
        self.rawValue = rawValue
    }
}
