import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

public extension KGFact {

    /// Bit 17 — the fact's filed-access floor is recorded in bits 18-35
    /// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor). A source re-grade never lowers an access field of a fact
    /// below its floor: each field becomes the stricter of the source's and
    /// the floor's. The floor is per field: a field holds the value this device
    /// filed the fact with where it filed it stricter than its source, and its
    /// laxest value otherwise (sensitivity normal 0, exportability public 32,
    /// trust raw 0; `FactSourceRegrade.laxestAccess`), which the merge passes
    /// through, so the fact follows its source both ways on that field:
    /// - a fact filed here holds its filed access until a re-grade first
    ///   writes it, so a clear bit 17 reads as the fields it holds stricter
    ///   than its source before that write, and the write records them
    ///   (`FactSourceRegrade.write`);
    /// - a fact arriving from a peer has its floor recorded as the stricter of
    ///   the sender's floor and the fields it is filed stricter than its held
    ///   source (`normalizedArrival`);
    /// - an accepted fact a tightening demotes takes the access it held while
    ///   accepted on every field (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor,
    ///   Demoted).
    /// A peer can add floor fields to a new row, never remove the ones this
    /// device's arrival rule sets, and never rewrite a held row's floor. Written
    /// to the row by direct updates; a demotion's event records the floor it
    /// sets through `AuditGate` (`FactSourceRegrade.accessFloorSlot`, the only
    /// gate slot over these bits; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope,
    /// Accepted facts). Every other writer of the
    /// operational bitmap preserves bits 17-36 (an identity refresh writes only
    /// `extractionAxesMask`). The derivation receiver does not compare these
    /// bits (`DerivationReceiver.receiverLocalOperationalBits`).
    ///
    /// Wire value: 1 << 17 = 131072 (0x20000). Never reuse this position.
    static let accessFloorRecordedMask: Int64 = 1 << 17
    /// Where the floor's access fields sit in `operationalBitmap`: adjective
    /// bits 6-23 (sensitivity, exportability, trust) shifted left by this
    /// many, so bits 18-35.
    static let accessFloorShift: Int64 = 12
    /// Bit 36 — the floor in bits 18-35 is final, treated per field and never
    /// re-derived: recorded per field (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
    /// Floor), or a stored whole floor
    /// conservatively marked by upgrade while `sourceDrawerID` is empty or
    /// names no drawer row, keeping the fields as stored. A live re-grade write that
    /// meets a stored whole floor also marks it, recording its fields through
    /// Never I-22 (`FactSourceRegrade.withoutI22`); a demotion can strengthen
    /// them to the accepted access. Every floor this build records sets it
    /// (`FactSourceRegrade.recordingFloor`).
    /// Bit 17 set with bit 36 clear is a floor recorded whole (written only
    /// by dev builds on 2026-10-07). On an active, pending or contested fact,
    /// the `mootx01 upgrade` lax repair re-derives it per field once and then
    /// marks it when a source is held; with no source held it only marks,
    /// keeping the fields as stored. Accepted and retired facts are outside
    /// that repair's scope (S-289). A floor carrying bit 36 is never re-derived,
    /// so a later upgrade cannot clear a field a source tightening has since met.
    ///
    /// Wire value: 1 << 36 = 68719476736. Never reuse this position.
    static let accessFloorPerFieldMask: Int64 = 1 << 36
    /// Bits 17-36: the recorded flag, the floor's three access fields and the
    /// per-field mark.
    static let accessFloorMask: Int64 = accessFloorRecordedMask | ((((1 << 24) - (1 << 6))) << accessFloorShift)
        | accessFloorPerFieldMask

    /// The fact's recorded filed-access floor as adjective access fields (bits
    /// 6-23, every other bit clear), or nil when none is recorded (bit 17
    /// clear), in which case the floor is read against the fact's source
    /// (`FactSourceRegrade.floor(operational:adjective:source:)`).
    var accessFloor: Int64? { Self.accessFloor(operational: operationalBitmap) }

    /// The recorded filed-access floor an operational bitmap carries, as
    /// adjective access fields (bits 6-23), or nil when bit 17 is clear.
    static func accessFloor(operational: Int64) -> Int64? {
        guard operational & accessFloorRecordedMask != 0 else { return nil }
        return (operational >> accessFloorShift) & ((1 << 24) - (1 << 6))
    }
}
