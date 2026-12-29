// FactsCommand.swift
//
// Estate-wide settings for extracted facts (contract 2.0.0 C17).
//
//   facts floor            print the estate's fact confidence floor
//   facts floor <VALUE>    set it (a number in [0, 1]), then print it read back
//
// An extracted fact whose confidence is below the floor is not stored and is
// never shown for review. The floor applies when facts are stored, so raising
// it never deletes a stored fact. An estate that has never set one reads 0.
//
// `--db <value>` selects the estate the way `preference` does. No daemon
// restart is needed: the extraction duty reads the floor at the start of each
// batch.

import ArgumentParser
import FactExtractionKit
import Foundation
import GeniusLocusKit

struct FactsCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "facts",
        abstract: "Read or set estate-wide settings for extracted facts.",
        subcommands: [FactsFloorCommand.self]
    )
}

