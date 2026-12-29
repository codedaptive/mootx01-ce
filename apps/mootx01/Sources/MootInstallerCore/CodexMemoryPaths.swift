// CodexMemoryPaths.swift
//
// Codex-native memory: path math for the feature's files and Codex's own.

import Foundation

public enum CodexMemoryPaths {
    public static func root(homeDirectory: URL) -> URL {
        homeDirectory.appendingPathComponent(".mootx01/codex-memory", isDirectory: true)
    }

    public static func configuration(homeDirectory: URL) -> URL {
        root(homeDirectory: homeDirectory).appendingPathComponent("config.json")
    }

    public static func sessions(homeDirectory: URL) -> URL {
        root(homeDirectory: homeDirectory).appendingPathComponent("sessions", isDirectory: true)
    }

    public static func chronicleIndex(homeDirectory: URL) -> URL {
        root(homeDirectory: homeDirectory).appendingPathComponent("chronicle-index.json")
    }

    public static func codexHome(homeDirectory: URL, environment: [String: String]) -> URL {
        if let override = environment["CODEX_HOME"], !override.isEmpty {
            return URL(fileURLWithPath: override, isDirectory: true)
        }
        return homeDirectory.appendingPathComponent(".codex", isDirectory: true)
    }

    public static func codexConfig(homeDirectory: URL, environment: [String: String]) -> URL {
        codexHome(homeDirectory: homeDirectory, environment: environment)
            .appendingPathComponent("config.toml")
    }

    public static func chronicleRoot(homeDirectory: URL, environment: [String: String]) -> URL {
        codexHome(homeDirectory: homeDirectory, environment: environment)
            .appendingPathComponent("memories_extensions/chronicle", isDirectory: true)
    }

    public static func stateFile(sessionID: String, homeDirectory: URL) -> URL {
        let safe = sessionID.unicodeScalars.map { scalar -> Character in
            let allowed = CharacterSet.alphanumerics.contains(scalar) || scalar == "-" || scalar == "_"
            return allowed ? Character(String(scalar)) : "_"
        }
        let name = String(safe.prefix(120))
        return sessions(homeDirectory: homeDirectory)
            .appendingPathComponent(name.isEmpty ? "unknown.json" : "\(name).json")
    }
}
