// CodexConfigWriter+WriteError.swift
//
// Codex-native memory: the writer's POSIX failure.

import Foundation

extension CodexConfigWriter {
    /// Thrown when a POSIX syscall in the write path fails. `errno` is the
    /// C `errno` value captured immediately after the failing call.
    public struct WriteError: Error, Equatable {
        public let path: String
        public let errno: Int32
    }
}
