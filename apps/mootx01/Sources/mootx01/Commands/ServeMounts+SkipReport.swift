// ServeMounts+SkipReport.swift
//
// The skip report of a mount (stderr and the platform log) and the typed skip reasons.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import AriaResident
import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import MootProductIdentity
import PersistenceKit
import os

extension ServeMounts {
    /// The serve's OSLog channel: subsystem `com.mootx01.kit`, category `mootx01.Serve`
    /// (module `mootx01`, topic `Serve`, the form `mootx01.HookCapture` uses).
    static let platformLog = Logger(
        subsystem: MootProductIdentity.Logging.subsystem,
        category: MootProductIdentity.Logging.category("mootx01", topic: "Serve"))

    /// Report a mount that cannot be served: build its line once (`skippedLine`), print it on
    /// stderr, and write it as a warning-level platform-log entry. A resident or launchd
    /// serve's stderr reaches nobody, so the platform log is where such a serve's skip is read.
    /// Pre-open checks and mount-open failures call this; resident admission prints its own line.
    ///
    /// Neither write throws or waits on a reader: `StderrLogger.log` swallows a failed write,
    /// and an OSLog call hands the entry to the logging system and returns. The serve carries
    /// on whatever happens to either.
    ///
    /// Stderr gets the line verbatim. The platform-log entry must not expose a path (S-223 Q3),
    /// so it carries two fields: the line with the mount's own paths and then its path-shaped
    /// words redacted (`publicLogText`) as a `.public` field, readable in the persisted log, and
    /// the whole line as a `.private` field, which the persisted entry shows as `<private>`
    /// unless the system's private-data logging is enabled.
    ///
    /// - Parameters:
    ///   - name: The mount's registered name.
    ///   - reason: The typed message: one of the `…Reason` texts below.
    ///   - hint: The recovery clause that ends the line.
    ///   - privatePaths: The mount's own paths (`privatePaths(of:)`), replaced in the public
    ///     field before its word pass; empty for a mount with no record.
    static func reportSkipped(name: String, reason: String, hint: SkipHint, privatePaths: [String]) {
        let line = skippedLine(name: name, reason: reason, hint: hint)
        Logging.stderr.log(line)
        reportRuntimeSkipped(line, privatePaths: privatePaths)
    }

    /// Write one warning-level platform-log entry for a skip line already printed on stderr.
    /// Resident admission owns that stderr write, so this never prints the line again.
    ///
    /// - Parameters:
    ///   - line: The provider's line, kept byte for byte in the private field.
    ///   - privatePaths: All known mount paths, written and resolved, redacted before the word pass.
    static func reportRuntimeSkipped(_ line: String, privatePaths: [String]) {
        let redacted = publicLogText(line, privatePaths: privatePaths)
        if let sink = platformLogSink {
            sink(PlatformLogEntry(level: .warning, publicMessage: redacted, privateMessage: line))
        } else {
            platformLog.warning("\(redacted, privacy: .public) \(line, privacy: .private)")
        }
    }

    /// A recorded mount whose name the install catalog no longer registers.
    static func unregisteredReason(name: String) -> String {
        "no estate named '\(name)' is registered"
    }

    static func missingEstateReason(directory: URL) -> String {
        "no estate at \(directory.path)"
    }

    /// A live resident already serves the mounted estate.
    static let liveResidentReason = "a live resident already serves it"

    /// A mounted estate whose at-rest posture cannot be resolved. The mount fails closed, as
    /// the served estate does: a ciphertext file whose key is missing is never reopened as
    /// plaintext.
    static func postureReason(error: any Error) -> String {
        "estate encryption posture unavailable: \(error)"
    }

    /// A mounted estate whose open failed: its raw storage open, its format stamp
    /// (`ServeCommand.EstateFormatRefusal`), or its open and wiring in the kit.
    ///
    /// An estate is served once. A repeat of a served directory or database file is skipped
    /// before its open (`HeldEstates`); an estate in other files with a served estate's UUID
    /// (a byte copy) is refused by the kit at its open (`GeniusLocusKitError.duplicateEstate`),
    /// and that refusal uses resident admission's canonical text, with the UUID in lower-case
    /// hyphenated form.
    ///
    /// - Parameters:
    ///   - error: What the open threw.
    ///   - servedEstateUUID: The served estate's UUID; duplicate text does not depend on it.
    static func openFailureReason(error: any Error, servedEstateUUID: UUID) -> String {
        if let kitError = error as? GeniusLocusKitError,
           case let .duplicateEstate(estateUUID: estateUUID) = kitError {
            return "estate \(estateUUID.uuidString.lowercased()) is already served; an estate is served once"
        }
        return "\(error)"
    }
}

#endif
