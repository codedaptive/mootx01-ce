// FactSourceRegrade+normalizedArrival.swift: one function of 169 lines (doc comment included); stays whole under the small-files conversion's no-logic-change rule.

import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// An inbound `kg_facts` row this device does not hold yet, filed under
    /// the stricter of what the peer sent and what its source holds here
    /// (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Arrival; `arrived(sent:held:)`).
    /// A fact a peer filed before it saw a re-grade this device already applied
    /// would otherwise keep the older access for good: no later trigger reaches
    /// it. The rule only tightens what the peer sent: copying a held value over
    /// it wholesale could make a fact more exportable or less sensitive here
    /// than where it was filed. It applies when the row is active, pending or
    /// contested and its source is held. An accepted row under a held source
    /// stricter on some field is filed contested with the stricter of each
    /// field (`stricter(fact:source:)`; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
    /// Receiver, An accepted arrival) and carries an
    /// `ArrivalDemotion`; under a source no stricter anywhere it is filed as
    /// sent, never widened. Every other row passes with its access as sent,
    /// and every column but the adjective and the floor bits passes unchanged.
    /// The row's filed-access floor (operational bits 17-36; LOCUSKIT_SPEC §
    /// FACT_SOURCE_REGRADE, Floor, Arrived):
    /// - **New row under a held source:** per field, the stricter of the
    ///   sender's floor (`readableFloor`, read only here, its trust not taken:
    ///   `withoutTrust`) and the fields where
    ///   the row is filed stricter than the held source
    ///   (`stricterFields(_:than:)`). A peer can add floor fields, never
    ///   remove the ones this device's arrival rule sets, so two devices
    ///   converge after a relaxation instead of one keeping its arrival access.
    ///   An accepted row filed contested takes the access it was sent with
    ///   while accepted (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Demoted),
    ///   joined with the sender's floor.
    /// - **New row with no held source:** the sender's floor; when the sender
    ///   sent none, the floor stays unrecorded, and the re-grade that runs when
    ///   the drawer lands derives it against the landed drawer
    ///   (`floor(operational:adjective:source:)`).
    /// - A covered new row's access is raised to its floor on each field.
    /// - A new row with no adjective has the peer's floor bits cleared, and a
    ///   sent bitmap with bit 17 clear has bits 18-36 cleared.
    /// - **Held row:** it keeps a recorded floor whatever the peer sends; when
    ///   none is recorded, the first upsert that sends an adjective records the
    ///   held row's floor (`floor`, against its held source) before the access
    ///   moves. The access an upsert sends is raised, on each field, to that
    ///   floor and to the held source's access, so it never lowers a held
    ///   fact below its source. `kg_facts` sync append-only, so this path is a
    ///   re-delivery; the rule holds on it anyway.
    /// An `id` or `sourceDrawerID` sent as anything but text is
    /// refused (`typeMismatch`). The access merge writes no audit event: the row is filed here
    /// as it arrives. The derivation receiver accepts such a row as at least as
    /// strict as its artifact (`KGFact.storedAccessAgrees`).
    static func normalizedArrival(table: String, _ values: [String: TypedValue],
                                  rows: any RowStore) async throws -> ArrivalFiling {
        let unchanged = ArrivalFiling(values: values, demotion: nil)
        guard table == "kg_facts" else { return unchanged }
        // A peer chooses each value's kind. An `id` or `sourceDrawerID` that is
        // not text would be stored (SQLite affinity) past this rule, so it is
        // refused, naming the column, never the value.
        for column in ["id", "sourceDrawerID"] {
            if let sent = values[column] {
                guard case .text = sent else {
                    throw StorageError.typeMismatch(column: column, expected: .text, actual: sent.typeDescription)
                }
            }
        }
        let adjective = try readableAdjective(values)
        var held: StorageRow?
        if let id = values["id"] {
            held = try await rows.query(table: "kg_facts", where: .eq(Column(table: "kg_facts", name: "id"), id),
                                        orderBy: [], limit: 1, offset: nil).first
        }
        var adjusted = values
        // The floor is this device's own (`KGFact.accessFloorRecordedMask`): a
        // held row keeps the floor it has, whatever the peer sends.
        // An upsert of a held row never lowers its access fields below the
        // floor (the held row's recorded floor, or, when none is recorded, the
        // fields its stored access holds stricter than its held source): the
        // peer's sent access is raised to it. When the upsert sends access and
        // no floor is recorded yet, the floor is recorded in the same write,
        // before the access moves: an unrecorded floor is read from the current
        // access, so a write that moved it without recording would make the
        // moved value the floor.
        if let held {
            let heldOperational = int64(held["operationalBitmap"])
            var heldSource: Int64?
            if let sourceID = LocusID.storageText(held["sourceDrawerID"]), !sourceID.isEmpty {
                heldSource = try await LocusID.preferredRow(table: "drawers", id: sourceID, rows: rows).map { int64($0["adjectiveBitmap"]) }
            }
            let heldFloor = floor(operational: heldOperational, adjective: int64(held["adjectiveBitmap"]),
                                  source: heldSource)
            let sentOperational = sentBits(values["operationalBitmap"])
            if let adjective {
                let operational = sentOperational ?? heldOperational
                setBits(&adjusted, "operationalBitmap", heldOperational & KGFact.accessFloorRecordedMask != 0
                    ? (operational & ~KGFact.accessFloorMask) | (heldOperational & KGFact.accessFloorMask)
                    : recordingFloor(operational, access: heldFloor))
                // The sent access is raised to the floor and to the held source's
                // access: a per-field floor leaves the unfloored fields at their
                // laxest, so the floor alone would let a re-delivered row lower
                // a held fact below its source, which no arrival may do.
                let bound = heldSource.map { stricter(fact: heldFloor, source: $0 & accessMask) } ?? heldFloor
                let floored = stricter(fact: adjective, source: bound)
                if floored != adjective { setBits(&adjusted, "adjectiveBitmap", floored) }
            } else if let sentOperational {
                setBits(&adjusted, "operationalBitmap",
                        (sentOperational & ~KGFact.accessFloorMask) | (heldOperational & KGFact.accessFloorMask))
            }
            return ArrivalFiling(values: adjusted, demotion: nil)
        }
        // A new row with no adjective: no floor is taken from the peer, and
        // none is recorded (it reads as the access the row is stored with).
        guard let adjective else {
            if let sent = sentBits(values["operationalBitmap"]) {
                setBits(&adjusted, "operationalBitmap", sent & ~KGFact.accessFloorMask)
            }
            return ArrivalFiling(values: adjusted, demotion: nil)
        }
        let sentOperational = sentBits(values["operationalBitmap"])
        // The sender's floor, validated as the adjective is; read only here,
        // without its trust (`withoutTrust`).
        let senderFloor = try readableFloor(sentOperational).map(withoutTrust)
        var filed = adjective
        // nil: no floor recorded (no held source and none sent).
        var floorAccess = senderFloor
        var demotion: ArrivalDemotion?
        if case .text(let factID)? = values["id"], case .text(let sourceID)? = values["sourceDrawerID"],
           !sourceID.isEmpty, covers(adjective) || isAccepted(adjective),
           let source = try await LocusID.preferredRow(table: "drawers", id: sourceID, rows: rows) {
            let heldSource = int64(source["adjectiveBitmap"])
            let sent = senderFloor ?? laxestAccess
            if isAccepted(adjective) {
                // The stricter of each field, as a demotion on a held fact takes;
                // its floor is the access it held while accepted
                // (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Demoted).
                let stricterAccess = stricter(fact: adjective, source: heldSource)
                if stricterAccess != adjective {
                    do {
                        filed = try demoted(stricterAccess, operational: sentOperational ?? 0,
                                            provenance: sentBits(values["provenanceBitmap"]) ?? 0)
                    } catch {
                        // Names no peer-sent value, as the seam's other refusals do.
                        throw StorageError.constraintViolation(detail: "an accepted kg_facts row cannot be filed contested: \(error)")
                    }
                    demotion = ArrivalDemotion(factID: factID, sourceID: sourceID, sent: adjective)
                    floorAccess = stricter(fact: adjective & accessMask, source: sent)
                } else {
                    floorAccess = stricter(fact: stricterFields(adjective, than: heldSource), source: sent)
                }
            } else {
                filed = arrived(sent: adjective, held: heldSource)
                floorAccess = stricter(fact: stricterFields(filed, than: heldSource), source: sent)
            }
        }
        // A covered row is filed at least at its floor on each field.
        if let floorAccess, covers(filed) { filed = stricter(fact: filed, source: withoutI22(floorAccess)) }
        // The floor is this device's rule, never the bits the peer sent as
        // they are: recorded when there is one, cleared otherwise.
        let writtenOperational = floorAccess.map { recordingFloor(sentOperational ?? 0, access: $0) }
            ?? sentOperational.map { $0 & ~KGFact.accessFloorMask }
        if demotion != nil {
            // A demoted arrival passes the table check again over the row as
            // written (its floor raise and recorded floor), as the held-fact
            // demotion does over its written row. The state is already
            // contested, so `demoted` leaves the bits as they are.
            do {
                filed = try demoted(filed, operational: writtenOperational ?? 0,
                                    provenance: sentBits(values["provenanceBitmap"]) ?? 0)
            } catch {
                throw StorageError.constraintViolation(detail: "an accepted kg_facts row cannot be filed contested: \(error)")
            }
        }
        if filed != adjective { setBits(&adjusted, "adjectiveBitmap", filed) }
        if let writtenOperational { setBits(&adjusted, "operationalBitmap", writtenOperational) }
        return ArrivalFiling(values: adjusted, demotion: demotion)
    }
}
