// CodexMemoryConfiguration.swift
//
// Codex-native memory: the persisted feature configuration.

import Foundation

public struct CodexMemoryConfiguration: Codable, Equatable, Sendable {
    public var schemaVersion = 1
    public var enabled: Bool
    public var mode: CodexMemoryMode
    public var automaticRecall: Bool
    public var recallLimit: Int
    public var recallCharacterBudget: Int
    public var nativeMemorySnapshot: [String: CodexPriorSetting]?
    public var codexConfigBackupPath: String?

    public init(
        enabled: Bool = true,
        mode: CodexMemoryMode = .augment,
        automaticRecall: Bool = false,
        recallLimit: Int = 3,
        recallCharacterBudget: Int = 4_000,
        nativeMemorySnapshot: [String: CodexPriorSetting]? = nil,
        codexConfigBackupPath: String? = nil
    ) {
        self.enabled = enabled
        self.mode = mode
        self.automaticRecall = automaticRecall
        self.recallLimit = min(max(recallLimit, 1), 5)
        self.recallCharacterBudget = min(max(recallCharacterBudget, 500), 8_000)
        self.nativeMemorySnapshot = nativeMemorySnapshot
        self.codexConfigBackupPath = codexConfigBackupPath
    }
}
