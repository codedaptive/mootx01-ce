// DreamCommand+AlphaCycleLogLine.swift
//
// DreamCommand.alphaCycleLogLine: the stderr line after the REM-ALPHA cycle.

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

extension DreamCommand {
    /// The line `runRemCycles` logs after the REM-ALPHA cycle on estate `estateName`.
    static func alphaCycleLogLine(_ report: DreamingCycleReport, estateName: String) -> String {
        "mootx01 dream: REM-ALPHA cycle complete — " +
            "\(report.dreamedTunnelPairs.count) dreamed tunnel pair(s), " +
            "\(report.candidatesConsidered) candidate(s) considered, " +
            "\(report.suppressedDuplicates) suppressed for estate '\(estateName)'"
    }
}

#endif
