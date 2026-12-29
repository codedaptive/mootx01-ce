// ServeCommand+ResolveServedPosture.swift
//
// ServeCommand.resolveServedPosture: the served estate's at-rest posture, refusing the serve on a failure.

#if os(macOS)
import Foundation
import Security
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity
import AriaResident
import FactExtractionKit
import FactExtractionKitProviders
import MootFactExtractorActivation
import Darwin

extension ServeCommand {
    /// Resolve the served estate's at-rest posture, refusing the serve on a failure.
    ///
    /// - Parameter estate: The served estate.
    /// - Returns: The same result as `resolveAtRestPosture`.
    /// - Throws: `ExitCode.failure` after logging the refusal.
    static func resolveServedPosture(
        for estate: EstateRecord
    ) throws -> (encryption: EstateEncryptionConfig, posture: EstateOpenPosture.Posture, declaration: EstateManifest.Encryption?) {
        do {
            return try resolveAtRestPosture(for: estate)
        } catch {
            Logging.stderr.log(RequestedPosture.failureLine(
                command: "serve", error, otherwise: "mootx01 serve fatal: estate encryption posture unavailable: \(error)"))
            throw ExitCode.failure
        }
    }
}

#endif
