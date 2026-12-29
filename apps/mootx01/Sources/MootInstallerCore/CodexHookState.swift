// CodexHookState.swift
//
// Codex-native memory: per-session hook state.
//
// Codex-native memory lifecycle support. This deliberately consumes only the
// documented hook wire fields; in particular it never opens transcript_path.

import Foundation

public struct CodexHookState: Codable, Equatable, Sendable {
    public var observedMOOTRead = false
    public var observedMOOTWrite = false
    public var stopGateUsed = false
    public var compacted = false

    public init() {}
}
