// HookCaptureCommand.swift
//
// `mootx01 hook-capture`
//
// Claude Code PreToolUse hook handler for Harness Memory Mode.
// Invoked via `~/.mootx01/hooks/capture-harness-memory.sh`, which passes
// stdin through directly:
//
//   #!/bin/sh
//   exec "$HOME/.mootx01/bin/mootx01" hook-capture
//
// Stdin shape (Claude Code PreToolUse event):
// ```json
// {
//   "session_id": "<str>",
//   "hook_event_name": "PreToolUse",
//   "tool_name": "Write",
//   "tool_input": { "path": "...", "content": "..." },
//   "tool_use_id": "<str>"
// }
// ```
//
// Behavior:
//   1. Parse stdin as JSON; extract `tool_name` and `tool_input`.
//   2. If `tool_input.path` matches `<any>/.claude/projects/<slug>/memory/<name>`:
//      a. For Write: POST content to estate via daemon (location harness/<slug>/<name>).
//         Daemon unreachable → print allow decision, exit 0 (write through).
//         Daemon success  → print deny decision + teaching message, exit 0.
//      b. For Edit / MultiEdit: deny with teaching message (nothing on disk to edit).
//   3. If path does not match: exit 0 silently (allow, Claude Code default).
//
// Output (when a decision is needed): JSON to stdout, exit 0.
// Claude Code reads the permissionDecision field (option 2 deny mechanism):
// ```json
// {
//   "hookSpecificOutput": {
//     "hookEventName": "PreToolUse",
//     "permissionDecision": "deny",
//     "permissionDecisionReason": "..."
//   }
// }
// ```

import ArgumentParser
import Foundation
import MootProductIdentity
import GeniusLocusKit
import MootInstallerCore
import os

struct HookCaptureCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "hook-capture",
        abstract: "Claude Code PreToolUse hook for Harness Memory Mode (internal).",
        shouldDisplay: false // Not shown in `mootx01 --help`; invoked by the hook script.
    )

    func run() async throws {
        // Read all of stdin.
        let stdinData = try readStdin()
        guard let json = try? JSONSerialization.jsonObject(with: stdinData) as? [String: Any] else {
            // Unparseable stdin → allow (don't block Claude Code unexpectedly).
            return
        }

        let toolName = json["tool_name"] as? String ?? ""
        guard let toolInput = json["tool_input"] as? [String: Any],
              let targetPath = toolInput["path"] as? String else {
            return
        }

        // Check if the target is a Claude Code project memory file.
        guard let (slug, fileName) = HarnessMemoryMatcher.match(path: targetPath) else {
            // Not a project-memory path — allow.
            return
        }

        // Resolve the daemon port from the configuration directory's port file.
        let port = MootPaths.resolvedResidentPort(dataDir: EstateCatalog.configurationDirectory)
        // Hook path: 1s request / 2s resource to avoid freezing Claude Code.
        // The general LiveDaemonClient (5/10s) is kept for ingest, restore,
        // and enable/disable paths where long lens/synthesis calls are possible.
        let daemon = LiveDaemonClient(
            port: port,
            timeoutIntervalForRequest: 1,
            timeoutIntervalForResource: 2
        )

        // Observability counter: harness.capture.count (listed in MootInstallerCore/HarnessMemoryPaths.swift).
        switch toolName {
        case "Write":
            let content = toolInput["content"] as? String ?? ""
            await handleWrite(
                slug: slug, fileName: fileName, content: content,
                daemon: daemon, now: Date()
            )

        case "Edit", "MultiEdit":
            // There is no file on disk to edit — it was captured into the estate
            // the last time it was written. Deny with teaching message.
            printDeny(reason: HarnessMemoryMatcher.teachingMessage)

        default:
            // Unknown tool — allow.
            break
        }
    }
}
