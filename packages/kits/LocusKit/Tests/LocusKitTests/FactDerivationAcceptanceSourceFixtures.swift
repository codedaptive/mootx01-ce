// FactDerivationAcceptanceSourceFixtures.swift

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

/// The error a fixture source throws for every question.
struct SeamUnavailable: Error {}

/// The error the tripwire throws when an armed read names a GLK-owned table.
private struct TripwireTripped: Error {
    let read: String
}

/// The tables and ledger kit LocusKit must not read while a source is installed.
enum GLKOwned {
    static let formatTable = "glk_estate_format"
    static let acceptanceTable = "derivation_acceptance"
    static let formatKit = "GLKEstateFormat"
    static let tables: Set<String> = [formatTable, acceptanceTable]
}

/// Whether the tripwire is armed, and every GLK-owned read it saw while armed.
final class TripwireLog: Sendable {
    private let state = OSAllocatedUnfairLock<(armed: Bool, reads: [String])>(initialState: (false, []))

    func arm() { state.withLock { $0.armed = true } }
    var reads: [String] { state.withLock { $0.reads } }

    /// Records and throws when armed and `name` is GLK-owned.
    func check(_ name: String, owned: Bool) throws {
        let tripped = state.withLock { current -> Bool in
            guard current.armed, owned else { return false }
            current.reads.append(name)
            return true
        }
        if tripped { throw TripwireTripped(read: name) }
    }
}

/// One estate-format case: the `GLKEstateFormat` ledger version (0 = no ledger)
/// and the `estate-format` row (nil = missing).
struct AcceptanceFormatCase: Sendable, CustomStringConvertible {
    let ledger: Int
    let row: (major: Int64, minor: Int64)?
    var description: String { "ledger \(ledger), row \(row.map { "\($0.major).\($0.minor)" } ?? "missing")" }
}

/// Answers from fixed acceptance pointers keyed by work-key digest; the format
/// question answers `false` (these estates carry the protocol by branch 1).
struct FixedPointerSource: FactDerivationAcceptanceSource {
    let pointers: [String: FactDerivationAcceptancePointer]

    func carriesBindingProtocolByEstateFormat() async throws -> Bool { false }
    func acceptancePointer(workKeyDigest: String) async throws -> FactDerivationAcceptancePointer? {
        pointers[workKeyDigest]
    }
}

/// One bound fact's publication: the fact and the binding's result, work key and revision.
struct BoundFact {
    let fact: KGFact
    let context: FactDerivationPublicationContext
    var matchingPointer: FactDerivationAcceptancePointer {
        FactDerivationAcceptancePointer(resultID: context.resultID, sourceRevisionDigest: context.sourceRevisionDigest)
    }
}
