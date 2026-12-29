// DreamCommand+DreamSession.swift
//
// DreamCommand's dream session seam: the session id it mints and the cycle it runs under it.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import NeuronKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import MootInstallerCore
import MootEstateOpen
import FactExtractionKit
import MootFactExtractorActivation
import MootProductIdentity
import Darwin

// The dream session seam: the CLI is the access surface, so it mints the
// session id and hands it to NeuronKit (R-139); the kit takes it as a parameter.
extension DreamCommand {
    /// Mints the session id for one `mootx01 dream` invocation: a lowercase
    /// hyphenated 8-4-4-4-12 UUID. The access surface mints it (R-139) so the
    /// dreaming markers this command writes carry an id the caller chose,
    /// rather than one NeuronKit invented. Distinct from the lease's instance
    /// token, which keeps the uppercase `uuidString` form.
    static func mintDreamSessionID() -> String {
        UUID().uuidString.lowercased()
    }

    /// Runs one REM-ALPHA cycle under `sessionID` at `now` and returns its
    /// report. Both pass straight through to
    /// `DreamingDaemon.triggerDreamingCycle(now:sessionID:)`: the kit takes the
    /// clock and the session id as parameters and never reads or mints its own
    /// (R-139).
    static func runDreamingCycle(
        _ dreaming: DreamingDaemon, now: Date, sessionID: String
    ) async throws -> DreamingCycleReport {
        try await dreaming.triggerDreamingCycle(now: now, sessionID: sessionID)
    }
}

#endif
