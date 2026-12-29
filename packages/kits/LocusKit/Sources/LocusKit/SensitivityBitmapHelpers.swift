import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

// MARK: - Internal bitmap helpers

/// Extract the sensitivity raw value from an adjectiveBitmap TypedValue.
///
/// Bits 6–11 of the Int64 bitmap carry the 6-bit sensitivity axis per
/// LocusKit/Adjectives.swift (AdjectiveSensitivity: normal=0 / elevated=16 /
/// restricted=32 / secret=48). The scale-gapped encoding gives each declared
/// raw a higher tier than the one below it. The raw is returned as stored; an
/// undeclared raw is read as `.secret` by `exceedsCeiling`, not by its value.
///
/// Returns nil for TypedValue cases that are not bitmap/int (unrecognised encoding
/// or absent column). A nil result passes through — tables without an
/// adjectiveBitmap are not sensitivity-gated.
func sensitivityRaw(from value: TypedValue) -> Int? {
    let raw: Int64
    switch value {
    case .bitmap(let v): raw = v
    case .int(let v): raw = v
    default: return nil
    }
    return Int((raw >> 6) & 0x3F)
}

/// True when the row encoded in `values` carries a sensitivity tier above `ceiling`.
///
/// The gate is table-agnostic: it reads the `adjectiveBitmap` column wherever the
/// row carries one. In the standard estate schema `drawers`, `tunnels`,
/// `kg_facts`, `proposals`, `associations` and `learned_references` carry it and
/// are gated; a row missing the column (`diary`) returns false and passes through.
///
/// An undeclared sensitivity raw counts as `.secret` (raw 48), the reading
/// `Drawer.adjectiveSensitivity` gives. It exceeds every ceiling but `.secret`,
/// so an undeclared raw is refused by a `.normal`, `.elevated` or `.restricted`
/// ceiling rather than being admitted as if it were a low tier.
func exceedsCeiling(_ values: [String: TypedValue]?, ceiling: AdjectiveSensitivity) -> Bool {
    guard let bitmapValue = values?["adjectiveBitmap"],
          let raw = sensitivityRaw(from: bitmapValue) else { return false }
    let effective = AdjectiveSensitivity(rawValue: raw) ?? .secret
    return effective.rawValue > ceiling.rawValue
}

/// Refuses an inbound row, on any table, that sends `adjectiveBitmap` under
/// another ASCII letter case (`StorageError.constraintViolation` naming the
/// column, never the key or value). The ceiling reads the column by exact name
/// and SQLite folds column names, so such a key would be stored under the real
/// column with the ceiling never having read it. ASCII folding only, as SQLite
/// folds and as the inbound seam's `FactSourceRegrade.refuseCaseVariantColumns`
/// does. Runs before the ceiling on `insertSync` and `upsertSync`
/// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, The ceiling (Swift, 3.61.0)).
func refuseCaseVariantAdjective(_ values: [String: TypedValue]) throws {
    for key in values.keys
    where key != "adjectiveBitmap" && key.allSatisfy(\.isASCII) && key.lowercased() == "adjectivebitmap" {
        throw StorageError.constraintViolation(detail: "adjectiveBitmap: sent under another letter case")
    }
}

/// Refuses an inbound row, on any table, whose `adjectiveBitmap` is sent as
/// anything but an int or bitmap (`StorageError.typeMismatch` naming the
/// column and the type sent, never the value). The ceiling cannot read such a
/// value (`sensitivityRaw` returns nil), and SQLite's INTEGER affinity would
/// store text "3072" or real 3072.0 as the integer 3072, secret, past the
/// ceiling: the gate fails closed on a value it cannot read. Runs before the
/// ceiling on `insertSync` and `upsertSync`, beside
/// `refuseCaseVariantAdjective`; the inbound seam's
/// `FactSourceRegrade.readableAdjective` refuses the same on drawers, kg_facts
/// and tunnels, and this covers every other table.
func refuseUnreadableAdjective(_ values: [String: TypedValue]) throws {
    switch values["adjectiveBitmap"] {
    case nil, .bitmap?, .int?: return
    case let sent?:
        throw StorageError.typeMismatch(column: "adjectiveBitmap", expected: .bitmap, actual: sent.typeDescription)
    }
}

/// Refuses an inbound row, on any table, whose `adjectiveBitmap` no row may
/// hold (`FactSourceRegrade.unfileableAccess`): a sensitivity field off the four
/// tiers, a trust field above 6, or secret with public, I-22
/// (`StorageError.constraintViolation` naming the field, never the value). Runs
/// after the ceiling, so a raw above the ceiling keeps its ceiling refusal, and
/// before the inbound seam, whose `FactSourceRegrade.readableAdjective` refuses
/// the same on drawers, kg_facts and tunnels with the same text. Proposals,
/// associations and learned_references carry the same layout and reach no
/// later rule, so this is their refusal (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
/// Receiver, The ceiling, both ports).
func refuseUnfileableAdjective(_ values: [String: TypedValue]) throws {
    switch values["adjectiveBitmap"] {
    case .bitmap(let bits)?, .int(let bits)?:
        if let detail = FactSourceRegrade.unfileableAccess(bits) {
            throw StorageError.constraintViolation(detail: detail)
        }
    default: return
    }
}
