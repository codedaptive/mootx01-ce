// FactsFloorCommand.swift
//
// `mootx01 facts floor`: print the estate's fact confidence floor, or set it to a number in [0, 1].

import ArgumentParser
import FactExtractionKit
import Foundation
import GeniusLocusKit

struct FactsFloorCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "floor",
        abstract: "Print the fact confidence floor, or set it to a number in [0, 1].",
        discussion: "Extracted facts whose confidence is below the floor are not stored and are never shown for review. Facts already stored are kept. An estate that has never set a floor reads 0."
    )

    // `.allUnrecognized` so a negative number reaches the range check and is refused as a floor,
    // not as an unknown option.
    @Argument(parsing: .allUnrecognized, help: "New floor, a number in [0, 1]. Omit to print the current floor.")
    var values: [String] = []

    @Option(name: .long, help: "Estate to read or write: a registered name, or a pathname to attach a transient estate. Default: the active estate.")
    var db: String?

    func run() async throws {
        guard values.count <= 1 else { throw ValidationError("facts floor takes at most one value") }
        guard let text = values.first else {
            let floor = try await withOpenEstate(db: db, command: "facts") { kit, handle in
                try await kit.provisionedFactConfidenceFloor(for: handle)
            }
            print(GeniusLocusKit.factConfidenceFloorText(floor))
            return
        }
        guard let parsed = Double(text), let floor = try? FactConfidenceFloor.validated(parsed) else {
            throw ValidationError("invalid floor '\(text)'; the fact confidence floor is a number in [0, 1]")
        }
        // Print what the estate holds after the write: the read-back proof the value landed.
        let stored = try await withOpenEstate(db: db, command: "facts") { kit, handle in
            try await kit.provisionFactConfidenceFloor(floor, for: handle, now: Date())
            return try await kit.provisionedFactConfidenceFloor(for: handle)
        }
        print("fact_confidence_floor \(GeniusLocusKit.factConfidenceFloorText(stored))")
    }
}
