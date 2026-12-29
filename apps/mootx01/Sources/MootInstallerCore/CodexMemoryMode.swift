// CodexMemoryMode.swift
//
// Codex-native memory: how MOOT memory sits beside Codex's own.

import Foundation

public enum CodexMemoryMode: String, Codable, Sendable {
    case augment
    case mootOnly = "moot-only"
}
