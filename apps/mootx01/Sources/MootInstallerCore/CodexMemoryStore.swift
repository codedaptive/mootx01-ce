// CodexMemoryStore.swift
//
// Codex-native memory: load and save of configuration and session state.

import Foundation

public enum CodexMemoryStore {
    public static func load(homeDirectory: URL) -> CodexMemoryConfiguration? {
        let url = CodexMemoryPaths.configuration(homeDirectory: homeDirectory)
        guard let data = try? Data(contentsOf: url) else { return nil }
        return try? JSONDecoder().decode(CodexMemoryConfiguration.self, from: data)
    }

    public static func save(_ config: CodexMemoryConfiguration, homeDirectory: URL) throws {
        let url = CodexMemoryPaths.configuration(homeDirectory: homeDirectory)
        try secureWrite(config, to: url)
    }

    public static func loadState(sessionID: String, homeDirectory: URL) -> CodexHookState {
        let url = CodexMemoryPaths.stateFile(sessionID: sessionID, homeDirectory: homeDirectory)
        guard let data = try? Data(contentsOf: url),
              let state = try? JSONDecoder().decode(CodexHookState.self, from: data)
        else { return CodexHookState() }
        return state
    }

    public static func saveState(_ state: CodexHookState, sessionID: String, homeDirectory: URL) throws {
        try secureWrite(state, to: CodexMemoryPaths.stateFile(
            sessionID: sessionID, homeDirectory: homeDirectory))
    }

    public static func removeState(sessionID: String, homeDirectory: URL) {
        let url = CodexMemoryPaths.stateFile(sessionID: sessionID, homeDirectory: homeDirectory)
        try? FileManager.default.removeItem(at: url)
    }

    private static func secureWrite<T: Encodable>(_ value: T, to url: URL) throws {
        let dir = url.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: dir.path)
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        let data = try encoder.encode(value)
        try data.write(to: url, options: .atomic)
        try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: url.path)
    }
}
