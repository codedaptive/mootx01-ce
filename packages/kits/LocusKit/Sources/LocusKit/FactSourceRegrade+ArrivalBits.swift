import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// An integer or bitmap value's bits; nil for anything else or nothing.
    /// The seam has refused a non-integer `operationalBitmap` before this
    /// runs (`InboundDeviceLocalBits`).
    static func sentBits(_ value: TypedValue?) -> Int64? {
        switch value {
        case .bitmap(let v)?, .int(let v)?: return v
        default: return nil
        }
    }

    /// Writes `bits` into `values[column]`, keeping the kind the peer sent
    /// (int or bitmap); a bitmap when the peer sent none.
    static func setBits(_ values: inout [String: TypedValue], _ column: String, _ bits: Int64) {
        if case .int? = values[column] { values[column] = .int(bits) } else { values[column] = .bitmap(bits) }
    }

    /// The `adjectiveBitmap` an inbound drawers, kg_facts or tunnels row
    /// sends (tunnels: LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
    /// Refusals, Tunnels): nil when it sends none. Four
    /// refusals, each naming the field and never the value:
    /// - `typeMismatch` when it is not an int or bitmap, because storage
    ///   coercion (SQLite INTEGER affinity) would otherwise store a text or real
    ///   number as the peer's access bits past the ceiling gate and the re-grade;
    /// - `constraintViolation` when its sensitivity field (bits 6-11) is not one
    ///   of `sensitivityTiers`, or its trust field (bits 18-23) is not one of
    ///   `trustValues` (`undeclaredAccess`; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
    ///   Receiver, Refusals).
    ///   A local drawer write files declared values: `AuditGate.admit` refuses
    ///   any other value of the sensitivity and trust slots (`FieldSlot.admits`,
    ///   legal values from `AuditSensitivity` and `AuditTrust`). Production fact
    ///   writers copy a stored drawer's bits (or 0), and the public
    ///   `DrawerStore.addKGFact` refuses what this refuses
    ///   (`unfileableAccess`; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
    ///   Refusals). Admitted from a peer,
    ///   a raw between the tiers would decode as secret through the typed
    ///   accessors, rank as secret in the arrival merge, and be copied onto
    ///   facts by a re-grade; a trust raw above 6 would be refused by the
    ///   `.trustworthy` and `.trustAtMost` recall filters and read as ambient,
    ///   the least trusted, in the typed reader;
    /// - `constraintViolation` when it is secret (raw 48) and public (raw 32),
    ///   the combination I-22 forbids, which no row may carry; the tier check
    ///   alone would admit it.
    static func readableAdjective(_ values: [String: TypedValue]) throws -> Int64? {
        guard let bits = try sentAdjective(values) else { return nil }
        if let detail = unfileableAccess(bits) { throw StorageError.constraintViolation(detail: detail) }
        return bits
    }

    /// The `adjectiveBitmap` a row sends, nil when none; `typeMismatch` when it
    /// is not an int or bitmap.
    private static func sentAdjective(_ values: [String: TypedValue]) throws -> Int64? {
        switch values["adjectiveBitmap"] {
        case nil: return nil
        case .bitmap(let sent)?, .int(let sent)?: return sent
        case let sent?:
            throw StorageError.typeMismatch(column: "adjectiveBitmap", expected: .bitmap, actual: sent.typeDescription)
        }
    }

    /// Why an adjective bitmap holds an undeclared access value: its
    /// sensitivity field (bits 6-11) is not one of `sensitivityTiers`, or its
    /// trust field (bits 18-23) is not one of `trustValues`. Nil when both are
    /// declared. The text names the field, never the value.
    static func undeclaredAccess(_ bits: Int64) -> String? {
        if !sensitivityTiers.contains(BitField.extractField(bits, shift: 6, width: 6)) {
            return "adjectiveBitmap: the sensitivity field (bits 6-11) is not one of the four tiers"
        }
        if !trustValues.contains(BitField.extractField(bits, shift: 18, width: 6)) {
            return "adjectiveBitmap: the trust field (bits 18-23) is not one of the declared trust values"
        }
        return nil
    }

    /// Why no row may hold an adjective bitmap: an undeclared value
    /// (`undeclaredAccess`), or secret sensitivity with public exportability
    /// (I-22). Nil when it is fileable. The seam's refusal for drawers, kg_facts
    /// and tunnels, and the refusal of `DrawerStore.addKGFact`, `addTunnel` and
    /// `updateTunnelAdjBitmap` (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
    /// Refusals, Tunnels, and The local tunnel writers).
    static func unfileableAccess(_ bits: Int64) -> String? {
        if let detail = undeclaredAccess(bits) { return detail }
        if withoutI22(bits) != bits {
            return "adjectiveBitmap: secret sensitivity (bits 6-11) with public exportability (bits 12-17), I-22"
        }
        return nil
    }
}
