// ServeCommand+ResidentServeOverride.swift
//
// ServeCommand's resident-transport override for tests and the resident scorer activation.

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
    /// The resident transport's lifetime, handed to `AriaResident.runResidentDaemon` as its
    /// `serve` closure. Exists for tests: a test binds a closure that receives the host roster
    /// (the served estate's host first, then one per opened mount, in mount order) and
    /// returns, so an HTTP serve runs to its normal end in this process without binding its
    /// port. Production leaves it nil, and nil is `runResidentDaemon`'s own default: the
    /// built-in HTTP server serves until the process is terminated. No signal handling is
    /// attached to it.
    @TaskLocal static var residentServeOverride: (@Sendable ([EstateHostStatus]) async throws -> Void)?

    /// Activates the resident's recall and live lattice scorers before its workers start.
    /// Builders install their sibling child into `mootai`; production uses the process slot.
    static func activateResidentScorers(
        kit: GeniusLocusKit, handle: EstateHandle, settingsDirectory: URL, executableURL: URL,
        posture: EstatePosture, mootai: ProcessModelRuntime.MootAIChildSlot = ProcessModelRuntime.mootaiChild
    ) async throws {
        await RecallCompressionBuilder.activate(settingsDirectory: settingsDirectory, executableURL: executableURL,
                                                estate: handle, mootai: mootai)
        if posture != .frozen,
           let activation = LatticeScorerBuilder.build(settingsDirectory: settingsDirectory,
                                                       executableURL: executableURL, mootai: mootai) {
            try await kit.activateLatticeScorer(activation, for: handle)
        }
    }
}

#endif
