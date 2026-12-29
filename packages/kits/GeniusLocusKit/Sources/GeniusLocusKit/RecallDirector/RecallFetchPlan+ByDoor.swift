// RecallFetchPlan+ByDoor.swift
//
// Part of the PLAN stage of the union-best recall; RecallFetchPlan.swift's
// header gives what the plan decides and why.

import Foundation
import LocusKit
import SynapseKit

extension RecallFetchPlan {
    /// The manifest key of the by-door selector: an Int64 of sixteen 4-bit
    /// nibbles, nibble `d` for door index `d` (`doorIndex`). Value 0 = the
    /// default (manifest `recall_formula`, else the mode default), 1 to 12 =
    /// the formula library in declaration order (`RecallFormula.allCases`),
    /// 13 to 15 reserved. `recall_formula_by_door.<wing>` overrides it for a
    /// frame naming that wing.
    static let byDoorMetaKey = "recall_formula_by_door"

    /// Door index per door name, fixed and never reassigned. Indexes 13 to 15
    /// are reserved; a seventeenth door opens `recall_formula_by_door_2` with
    /// the same layout. A request with no door, or a door not listed, takes no nibble.
    static let doorIndex: [String: Int] = [
        "memory_search": 0, "recall_shaped": 1, "recall_precise": 2, "recall_temporal": 3,
        "recall_walk": 4, "recall_connected": 5, "recall_distilled": 6, "recall_vague": 7,
        "recall_similar": 8, "recall_scoped": 9, "memory_recall_transcript": 10, "synthesize": 11,
        "recall_composed": 12,
    ]

    /// Parse a by-door word as the manifest stores it: a decimal Int64, or
    /// `0x` followed by up to sixteen hex digits read as the word's 64-bit
    /// pattern; anything else is nil.
    static func parseByDoorWord(_ raw: String) -> Int64? {
        let text = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        if text.hasPrefix("0x") || text.hasPrefix("0X") {
            let hex = text.dropFirst(2)
            guard !hex.isEmpty, hex.count <= 16, let bits = UInt64(hex, radix: 16) else { return nil }
            return Int64(bitPattern: bits)
        }
        return Int64(text)
    }

    /// A by-door word whose nibble for the door holds a reserved value.
    struct ReservedByDoorNibble: Error, Equatable, Sendable {
        let key: String
        let door: Int
        let value: Int
    }

    /// The formula the by-door word selects for door index `door`: nil for
    /// nibble 0 (the default applies); `allCases[nibble − 1]` for 1 to 12.
    /// - Throws: `ReservedByDoorNibble` naming the key for 13 to 15.
    static func byDoorFormula(_ word: Int64, door: Int) throws -> RecallFormula? {
        precondition((0..<16).contains(door), "door index \(door) outside the word's sixteen nibbles")
        let nibble = Int((UInt64(bitPattern: word) >> UInt64(4 * door)) & 0xF)
        if nibble == 0 { return nil }
        let library = RecallFormula.allCases
        guard nibble <= library.count else {
            throw ReservedByDoorNibble(key: byDoorMetaKey, door: door, value: nibble)
        }
        return library[nibble - 1]
    }
}
