// HookCaptureCommand+HandleWrite.swift
//
// HookCaptureCommand.handleWrite: file a captured memory write through the daemon, with the log only it uses.

import ArgumentParser
import Foundation
import MootProductIdentity
import GeniusLocusKit
import MootInstallerCore
import os

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "mootx01.HookCapture")

extension HookCaptureCommand {
    // MARK: - Write handler

    /// - Parameter now: capture timestamp; injected so tests can pass a fixed clock.
    ///   Callers pass `Date()` — `Date()` is called once at the outermost call
    ///   site (`run()`) so the timestamp is deterministic for the full call tree.
    internal func handleWrite(
        slug: String,
        fileName: String,
        content: String,
        daemon: some DaemonClient,
        now: Date
    ) async {
        // Skip the ping() round-trip — go straight to fileMemory(). The catch
        // block already handles daemon-down (throws → printAllow). Dropping ping
        // saves one HTTP round-trip on the hook path; with 1s/2s timeouts a
        // ping+file failure would block Claude Code for up to 2s instead of 1s.
        let location = "harness/\(slug)/\(fileName)"
        let kind: String? = fileName.lowercased() == "memory.md" ? "list" : nil
        let subject = HarnessMemoryIngest.extractSubject(from: content, fileName: fileName)
        do {
            let confirmed = try await daemon.fileMemory(
                location: location,
                content: content,
                subject: subject,
                eventTime: now,
                kind: kind
            )
            if confirmed {
                printDeny(reason: HarnessMemoryMatcher.teachingMessage)
            } else {
                // Estate accepted but didn't confirm — allow as fallback.
                printAllow()
            }
        } catch {
            // Any error calling the daemon (including unreachable) → allow (write through).
            log.warning("hook-capture daemon call failed, allowing write-through: \(error)")
            printAllow()
        }
    }
}
