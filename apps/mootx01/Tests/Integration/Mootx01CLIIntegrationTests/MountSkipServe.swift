// MountSkipServe.swift
//
// Runs a real resident serve in this process for the multi-estate mount tests:
//   - the transport seam (`ServeCommand.residentServeOverride`) receives the host roster,
//     records which estates the resident serves, and returns, so the serve ends normally
//     (exit 0) without binding its port;
//   - the identity seam (`ServeMounts.registeredIdentityKeyStoreOverride`) gives every mount,
//     which is always a registered estate, an in-memory identity key store, so nothing here
//     reaches the login Keychain;
//   - the subject rider is off, so no on-device model producer is registered;
//   - the platform-log sink (`ServeMounts.platformLogSink`, bound by `MultiEstateMountCLI.run`)
//     records the warning-level entry each skip report writes beside its stderr line (the line
//     as its private field, the line with its paths redacted as its public text), so the test
//     compares the texts without reading the system log.
// The served estate is a transient `--db <dir>` estate (identity in memory, plaintext), so
// it never reaches the Keychain either.
//
// The skip line's shape is written out here (`MountSkipServe.skipLine`), not taken from the
// production builder, so the test pins the text. The shared checks are in
// MountSkipServe+Expect.swift.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import Mootx01TestSupport
@testable import mootx01

/// Runs a resident serve in this process with both serve seams bound.
enum MountSkipServe {

    /// A resident serve opens and wires every estate it serves and starts a host for each.
    /// The first serve in a process also pays the one-time runtime warm-up, which measured
    /// up to 27.5 s on a loaded machine, so the deadline is wide.
    static let timeout: Duration = .seconds(180)

    /// The explicit port the serves name. The transport seam returns before anything binds
    /// it, and an explicit port is never probed.
    static let port: UInt16 = 19133

    /// The line a skipped mount is reported with, written out as R-301 shapes it. The hint
    /// names the commands that clear the problem: a mount the install catalog records (and
    /// this serve applies) is cleared by `db unmount`; a mount named by a `--mount` argument
    /// is cleared by dropping that argument; a mount that is both needs both.
    ///
    /// - Parameters:
    ///   - name: The mount's registered name.
    ///   - reason: The typed message.
    ///   - recorded: The mount is one of the recorded mounts this serve applies.
    ///   - flagged: A `--mount` argument names the mount.
    static func skipLine(_ name: String, reason: String, recorded: Bool, flagged: Bool) -> String {
        let head = "mootx01 serve: mount '\(name)' skipped: \(reason)"
        switch (recorded, flagged) {
        case (true, true):
            return "\(head); run `mootx01 db unmount \(name)` and remove `--mount \(name)` from the command."
        case (true, false):
            return "\(head); run `mootx01 db unmount \(name)`."
        default:
            return "\(head); remove `--mount \(name)` from the command."
        }
    }

    /// Run `mootx01 <arguments>` with the transport and identity seams bound and the subject
    /// rider off.
    ///
    /// - Returns: The run, and the estates the resident transport was handed (nil when the
    ///   serve never reached its transport).
    static func run(_ arguments: [String],
                    in scratch: MultiEstateMountScratch) async throws -> (MultiEstateMountRun, [ServedEstate]?) {
        let recorder = ServedRosterRecorder()
        let run = try await FormatStampFixture.withSubjectRiderOff {
            try await ServeMounts.$registeredIdentityKeyStoreOverride.withValue(InMemoryEstateIdentityKeyStore()) {
                try await ServeCommand.$residentServeOverride.withValue({ roster in
                    recorder.record(roster.map {
                        ServedEstate(name: $0.handle.estateName, uuid: $0.handle.estateUUID)
                    })
                }) {
                    try await MultiEstateMountCLI.run(arguments, in: scratch, timeout: timeout)
                }
            }
        }
        return (run, recorder.value)
    }

    /// The estate UUID the database's manifest table holds.
    static func estateUUID(of record: EstateRecord) throws -> UUID {
        let text = try FormatStampFixture.rawValue(
            record, "SELECT value FROM manifest WHERE key = 'estate_uuid'")
        guard let text, let uuid = UUID(uuidString: text) else {
            throw FormatStampFixtureError("no estate UUID in \(record.databaseURL.path)")
        }
        return uuid
    }

    /// Copy `source`'s database file over `target`'s, so the two are one estate (one UUID)
    /// under two names. The source is closed and has no sidecars.
    static func copyDatabase(from source: EstateRecord, to target: EstateRecord) throws {
        try FormatStampFixture.requireNoSidecars(source.directory, "before the copy")
        if FileManager.default.fileExists(atPath: target.databaseURL.path) {
            try FileManager.default.removeItem(at: target.databaseURL)
        }
        try FileManager.default.copyItem(at: source.databaseURL, to: target.databaseURL)
    }

    /// The paths of the registered estate `name` that its skip line can print
    /// (`ServeMounts.privatePaths`): its database path and directory, as written and resolved.
    static func paths(of name: String, in scratch: MultiEstateMountScratch) throws -> [String] {
        let record = try #require(try scratch.load().record(named: name))
        return ServeMounts.privatePaths(of: record)
    }
}
#endif
