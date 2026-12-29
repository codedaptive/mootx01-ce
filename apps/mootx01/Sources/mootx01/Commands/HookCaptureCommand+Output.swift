// HookCaptureCommand+Output.swift
//
// HookCaptureCommand's hook decisions on stdout (deny, allow) and its stdin reader.

import ArgumentParser
import Foundation
import MootProductIdentity
import GeniusLocusKit
import MootInstallerCore
import os

extension HookCaptureCommand {
    // MARK: - Output helpers

    /// Emit a JSON deny decision to stdout. Claude Code reads this and
    /// blocks the disk write, showing `reason` to the user.
    func printDeny(reason: String) {
        let output: [String: Any] = [
            "hookSpecificOutput": [
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": reason,
            ] as [String: Any]
        ]
        if let data = try? JSONSerialization.data(withJSONObject: output),
           let str = String(data: data, encoding: .utf8) {
            print(str)
        }
    }

    /// Emit a JSON allow decision to stdout. Used when daemon is unreachable
    /// so the session is not blocked.
    func printAllow() {
        let output: [String: Any] = [
            "hookSpecificOutput": [
                "hookEventName": "PreToolUse",
                "permissionDecision": "allow",
            ] as [String: Any]
        ]
        if let data = try? JSONSerialization.data(withJSONObject: output),
           let str = String(data: data, encoding: .utf8) {
            print(str)
        }
    }

    // MARK: - Stdin

    func readStdin() throws -> Data {
        var data = Data()
        let bufferSize = 4096
        var buffer = [UInt8](repeating: 0, count: bufferSize)
        while true {
            let count = read(STDIN_FILENO, &buffer, bufferSize)
            if count <= 0 { break }
            data.append(contentsOf: buffer[..<count])
        }
        return data
    }
}
