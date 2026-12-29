// CommunityCaptureCoordinator+Ledger.swift
// The durable capture request ledger (capture-ledger.json) and its idempotency checks (CORE-04).

import Foundation
import MootProductIdentity
import OSLog
import LocusKit

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Capture")

private enum CaptureLedgerError: Error {
    case encodingFailed
    case migrationVerificationFailed
}

extension CommunityCaptureCoordinator {

    // MARK: - Ledger persistence

    /// Read the current ledger from disk. Returns an empty dict if the file
    /// doesn't exist or is unparseable (fail-open on read, fail-closed on write).
    func readLedger() throws -> [String: LedgerEntry] {
        guard let data = try? Data(contentsOf: ledgerURL) else { return [:] }
        guard let decoded = try? JSONDecoder().decode([String: LedgerEntry].self, from: data) else {
            log.warning("capture: ledger parse failed — treating as empty")
            return [:]
        }
        // A sidecar may still hold a raw SHA-256 `contentHash` verifier, an offline
        // content oracle. The decoder ignores that field, so rewrite once to drop it.
        if data.range(of: Data("\"contentHash\"".utf8)) != nil {
            try writeLedger(decoded)
            let migrated = try Data(contentsOf: ledgerURL)
            guard migrated.range(of: Data("\"contentHash\"".utf8)) == nil else {
                throw CaptureLedgerError.migrationVerificationFailed
            }
        }
        return decoded
    }

    /// Write the updated ledger to disk atomically (write to .tmp, then rename).
    ///
    /// Atomic write ensures a crash mid-write never leaves a corrupt ledger.
    /// If the write fails, the existing ledger is preserved (fail-closed for
    /// future retries — the current capture succeeded at the estate level).
    func writeLedger(_ ledger: [String: LedgerEntry]) throws {
        guard let data = try? JSONEncoder().encode(ledger) else {
            throw CaptureLedgerError.encodingFailed
        }
        let tmpURL = ledgerURL.appendingPathExtension("tmp")
        do {
            try data.write(to: tmpURL, options: .atomic)
            // Atomic rename over ledgerURL.
            _ = try FileManager.default.replaceItemAt(ledgerURL, withItemAt: tmpURL)
        } catch {
            // If replaceItemAt fails (first write, destination doesn't exist yet),
            // fall back to a direct write.
            try data.write(to: ledgerURL, options: .atomic)
            try? FileManager.default.removeItem(at: tmpURL)
        }
    }

    // MARK: - Idempotency helpers

    /// True iff the stored ledger entry matches the given arguments exactly.
    /// Used to distinguish exact retry from request-conflict.
    ///
    /// Policy fields are checked against the ledger; content and subject are
    /// checked against the canonical Drawer inside the encrypted estate.
    func existingMatchesArguments(
        _ existing: LedgerEntry,
        drawer: Drawer,
        arguments: CaptureArguments
    ) -> Bool {
        existing.destinationID == arguments.destinationID
            && existing.sensitivity == arguments.sensitivity.rawValue
            && existing.exportEligible == arguments.exportEligible
            && existing.lanEligible == arguments.lanEligible
            && drawer.content == arguments.content
            && (drawer.subject ?? "") == arguments.subject
    }

    /// Versioned crash-recovery binding stored inside the encrypted estate.
    /// Content and subject are already present on the Drawer; this marker binds
    /// every remaining request field, including LAN eligibility, that cannot
    /// otherwise be reconstructed after an estate-commit/ledger-write crash.
    func recoveryMarker(requestKey: String, arguments: CaptureArguments) -> String {
        let binding = [
            arguments.destinationID,
            arguments.sensitivity.rawValue,
            arguments.exportEligible ? "1" : "0",
            arguments.lanEligible ? "1" : "0",
        ].joined(separator: "\0")
        return "moot_community_capture/\(requestKey)/v2/\(Data(binding.utf8).base64EncodedString())"
    }
}
