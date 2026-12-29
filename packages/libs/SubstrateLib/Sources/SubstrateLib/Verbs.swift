// Verbs.swift
//
// The nine substrate verbs per cookbook § 10:
//   capture, reanchor, mutate, withdraw, expunge,
//   recall, propose, associate, learn.
//
// The verbs are the substrate's public mutation API. Each verb:
//
//   1. Validates preconditions: the § 10 verb-edge table via
//      RowStateAutomaton.canTransition (mutate, withdraw); expunge
//      refuses accepted (S-3); isLegalRowState (capture, mutate; § 9.5 / I-22).
//   2. Takes the next audit stamp (the HLC's carry successor). A clock with
//      no successor refuses the verb with `counterExhausted` before
//      anything is written.
//   3. Computes the new row state.
//   4. Emits an audit event (§ 5) under that stamp.
//   5. Updates derived state (matrix tier § 6). In this reference no verb
//      recomputes a fingerprint: capture, propose, associate, and learn
//      take the caller's fingerprint, and reanchor leaves it unchanged.
//   6. Return shapes vary: `capture`, `propose`, `associate`, and
//      `learn` return `Result<RowId, SubstrateError>`; `reanchor`,
//      `mutate`, `withdraw`, and `expunge` return
//      `Result<(), SubstrateError>`; `recall` returns `[Row]`.
//
// This file is the verb orchestration layer. It imports `SubstrateTypes`
// and uses this directory's own `RowStateAutomaton`.
//
// Production substrates re-implement the verb dispatch with
// platform-appropriate persistence (SQLite tail, mmap'd bit-slice
// tensor); this reference is the scalar oracle for verb semantics.
//
// Cookbook references:
//   § 9    Row-state finite-state automaton (preconditions)
//   § 10   The nine verbs (this file and its Substrate+<Verb>.swift extensions)
//   § 5    Audit log as CRDT (audit emissions)
//   § 6    Matrix tier (derived-state updates)
//   § 3    Fingerprint (the caller computes it; no verb recomputes it)
//
// Kept whole past 150 lines: its members share the private `nextRowSeq`
// and the private helpers (allocRowId, appendAudit, isLegalRowState,
// extractFieldValues, extractState, setStateField); splitting them would
// widen their access.

import Foundation
import SubstrateTypes

// MARK: - Noun types and row layout
//
// NounType and LatticeAnchor are defined in SubstrateTypes.

// MARK: - Audit event
//
// AuditEvent is defined in SubstrateTypes.

// MARK: - The Substrate

/// In-memory substrate reference. Production code persists `rows`
/// and `auditEvents` to SQLite + the bit-slice tensor (§ 4.1-4.3);
/// the reference keeps them in memory for testability.
public struct Substrate {
    public let estateUuid: UUID
    public var rows: [UUID: Row]
    public var auditEvents: [AuditEvent]   // appended; treat as G-Set
    public var matrixF: MatrixF
    public var matrixO: MatrixO
    public var matrixT: MatrixT
    public var hlc: HLC
    public var rowCountActive: Int64       // not-tombstoned row count
    /// Counter read by `allocRowId()`. Starts at 0 and advances only when a
    /// capture mints a row. Private: callers never supply a row id.
    private var nextRowSeq: UInt64

    /// Creates the substrate for one estate, with an empty row set and
    /// audit log and the row-id counter at 0.
    ///
    /// Contract: one `Substrate` per estate (SUBSTRATELIB_SPEC § 5.1).
    /// Row ids come from this instance's own counter, so two instances
    /// on the same estate mint colliding row ids. Nothing here detects a
    /// second instance; the owner of the estate holds exactly one.
    ///
    /// - Parameters:
    ///   - estateUuid: the estate; its high 64 bits prefix every row id.
    ///   - hlc: the starting hybrid logical clock for audit events.
    public init(estateUuid: UUID, hlc: HLC) {
        self.estateUuid = estateUuid
        self.rows = [:]
        self.auditEvents = []
        self.matrixF = MatrixF()
        self.matrixO = MatrixO()
        self.matrixT = MatrixT()
        self.hlc = hlc
        self.rowCountActive = 0
        self.nextRowSeq = 0
    }

    // ============================================================
    // § 10.1 — capture
    // ============================================================

    /// Create a new row. State defaults to .active for non-proposal
    /// noun types and .pending for proposals.
    ///
    /// The row id is minted by the substrate (`allocRowId`), never by the
    /// caller and never at random. A capture rejected by the anchor or
    /// forbidden-combination checks, or refused for want of an audit
    /// stamp, mints no id.
    ///
    /// - Parameter ts: Caller-supplied epoch seconds for telemetry.
    ///   Pass `Date().timeIntervalSince1970` at the verb boundary.
    ///   Defaults to 0.0.
    ///   SubstrateLib never reads a clock internally — determinism
    ///   is preserved across all callers.
    @discardableResult
    public mutating func capture(
        nounType: NounType,
        adjectiveBitmap: Int64,
        operationalBitmap: Int64,
        provenanceBitmap: Int64,
        latticeAnchor: LatticeAnchor,
        fingerprint: Fingerprint256,
        lineageId: UUID? = nil,
        content: Data? = nil,
        actor: String = "capture",
        ts: Double = 0.0
    ) -> Result<UUID, SubstrateError> {
        if latticeAnchor.isNull { return .failure(.missingLatticeAnchor) }

        let initialState: RowState = (nounType == .proposal) ? .pending : .active

        // § 9.5 / I-22: forbidden combinations check.
        if let err = isLegalRowState(state: initialState,
                                      adjective: adjectiveBitmap,
                                      operational: operationalBitmap) {
            return .failure(err)
        }

        let stamp: HLC
        do { stamp = try nextStamp().get() } catch { return .failure(error) }

        let rowId = allocRowId()
        let row = Row(id: rowId, nounType: nounType, state: initialState,
                       adjectiveBitmap: adjectiveBitmap,
                       operationalBitmap: operationalBitmap,
                       provenanceBitmap: provenanceBitmap,
                       fingerprint: fingerprint,
                       latticeAnchor: latticeAnchor,
                       lineageId: lineageId, content: content)
        rows[rowId] = row
        if initialState != .tombstoned { rowCountActive &+= 1 }

        // F-matrix increment: every (field, bit) the row has set
        // contributes +1.
        do {
            var f = self.matrixF
            let rowBitmaps = RowBitmaps(
                adjective: adjectiveBitmap,
                operational: operationalBitmap,
                provenance: provenanceBitmap)
            f.applyRow(delta: 1, bitVector: rowBitmaps.bitVector())
            self.matrixF = f
        }
        // O-matrix increment: every ordered pair of (field, value)
        // in the row contributes +1.
        let fieldValues = extractFieldValues(adj: adjectiveBitmap,
                                              op: operationalBitmap,
                                              prov: provenanceBitmap)
        matrixO.applyRow(delta: 1, fieldValues: fieldValues)

        appendAudit(verb: "capture", rowId: rowId,
                     before: nil,
                     after: (adjectiveBitmap, operationalBitmap, provenanceBitmap),
                     beforeAnchor: nil, afterAnchor: latticeAnchor, actor: actor,
                     stamp: stamp)

        // Telemetry — off-path cost: single atomic load + branch; no
        // metric constructed when monitoring is disabled (the default).
        emitVerbCaptureCount(nounTypeRaw: "\(nounType.rawValue)", ts: ts)

        return .success(rowId)
    }

    // ============================================================
    // § 10.2 — reanchor
    // ============================================================

    @discardableResult
    public mutating func reanchor(
        rowId: UUID,
        newLatticeAnchor: LatticeAnchor,
        actor: String = "reanchor",
        ts: Double = 0.0
    ) -> Result<(), SubstrateError> {
        guard var row = rows[rowId] else { return .failure(.rowNotFound(rowId)) }
        if row.state == .tombstoned { return .failure(.alreadyTombstoned(rowId)) }
        if newLatticeAnchor.isNull { return .failure(.missingLatticeAnchor) }

        let stamp: HLC
        do { stamp = try nextStamp().get() } catch { return .failure(error) }

        let oldAnchor = row.latticeAnchor
        row.latticeAnchor = newLatticeAnchor
        // This reference does not recompute fingerprint Block 1; the caller
        // owns that via Fingerprint256 + SimHash. The verb only records the
        // anchor change.
        rows[rowId] = row

        appendAudit(verb: "reanchor", rowId: rowId,
                     before: (row.adjectiveBitmap, row.operationalBitmap, row.provenanceBitmap),
                     after: (row.adjectiveBitmap, row.operationalBitmap, row.provenanceBitmap),
                     beforeAnchor: oldAnchor, afterAnchor: newLatticeAnchor, actor: actor,
                     stamp: stamp)

        // Telemetry — off-path cost: single atomic load + branch.
        emitVerbReanchorCount(ts: ts)

        return .success(())
    }

    // ============================================================
    // § 10.3 — mutate
    // ============================================================

    @discardableResult
    public mutating func mutate(
        rowId: UUID,
        mutationKind: MutationKind,
        newAdjectiveBitmap: Int64,
        newOperationalBitmap: Int64? = nil,
        newProvenanceBitmap: Int64? = nil,
        actor: String = "mutate",
        ts: Double = 0.0
    ) -> Result<(), SubstrateError> {
        guard var row = rows[rowId] else { return .failure(.rowNotFound(rowId)) }
        if row.state == .tombstoned { return .failure(.alreadyTombstoned(rowId)) }

        // A state raw no RowState declares is refused before any transition
        // check, so it is never decoded to a state. The row and the audit
        // trail are untouched on refusal. Both ports check this before transitions.
        guard let newState = extractState(adjective: newAdjectiveBitmap) else {
            return .failure(.forbiddenStateCombination(
                "unknown state raw \(newAdjectiveBitmap & 0x3F)"))
        }
        let verbToken = mutationKind.rawValue

        // § 10 verb-edge precondition check (RowStateAutomaton.verbTable).
        if !RowStateAutomaton.canTransition(from: row.state, to: newState,
                                             viaVerb: verbToken) {
            return .failure(.invalidStateTransition(
                from: row.state, to: newState, verb: verbToken))
        }
        // § 9.5 / I-22 forbidden-combination check.
        let nextOperational = newOperationalBitmap ?? row.operationalBitmap
        if let err = isLegalRowState(state: newState,
                                      adjective: newAdjectiveBitmap,
                                      operational: nextOperational) {
            return .failure(err)
        }

        let stamp: HLC
        do { stamp = try nextStamp().get() } catch { return .failure(error) }

        let beforeBitmaps = (row.adjectiveBitmap, row.operationalBitmap, row.provenanceBitmap)
        let wasActive = row.state != .tombstoned
        row.state = newState
        row.adjectiveBitmap = newAdjectiveBitmap
        if let op = newOperationalBitmap   { row.operationalBitmap = op }
        if let pr = newProvenanceBitmap    { row.provenanceBitmap  = pr }
        let afterBitmaps = (row.adjectiveBitmap, row.operationalBitmap, row.provenanceBitmap)
        rows[rowId] = row

        let nowActive = row.state != .tombstoned
        if wasActive && !nowActive { rowCountActive &-= 1 }
        else if !wasActive && nowActive { rowCountActive &+= 1 }

        // Matrix update: delta against old vs new bitmaps.
        do {
            var f = self.matrixF
            let beforeRowBitmaps = RowBitmaps(
                adjective: beforeBitmaps.0,
                operational: beforeBitmaps.1,
                provenance: beforeBitmaps.2)
            f.applyRow(delta: -1, bitVector: beforeRowBitmaps.bitVector())
            let afterRowBitmaps = RowBitmaps(
                adjective: afterBitmaps.0,
                operational: afterBitmaps.1,
                provenance: afterBitmaps.2)
            f.applyRow(delta: 1, bitVector: afterRowBitmaps.bitVector())
            self.matrixF = f
        }
        matrixO.applyRow(delta: -1,
                          fieldValues: extractFieldValues(adj: beforeBitmaps.0,
                                                            op: beforeBitmaps.1,
                                                            prov: beforeBitmaps.2))
        matrixO.applyRow(delta: 1,
                          fieldValues: extractFieldValues(adj: afterBitmaps.0,
                                                            op: afterBitmaps.1,
                                                            prov: afterBitmaps.2))

        appendAudit(verb: "mutate." + verbToken, rowId: rowId,
                     before: beforeBitmaps, after: afterBitmaps,
                     beforeAnchor: row.latticeAnchor, afterAnchor: row.latticeAnchor,
                     actor: actor, stamp: stamp)

        // Telemetry — off-path cost: single atomic load + branch.
        emitVerbMutateCount(mutationKindToken: verbToken, ts: ts)

        return .success(())
    }

    // ============================================================
    // § 10.4 — withdraw
    // ============================================================

    @discardableResult
    public mutating func withdraw(
        rowId: UUID,
        actor: String = "withdraw",
        ts: Double = 0.0
    ) -> Result<(), SubstrateError> {
        guard var row = rows[rowId] else { return .failure(.rowNotFound(rowId)) }
        if !RowStateAutomaton.canTransition(from: row.state, to: .withdrawn,
                                             viaVerb: "withdraw") {
            return .failure(.invalidStateTransition(
                from: row.state, to: .withdrawn, verb: "withdraw"))
        }
        let stamp: HLC
        do { stamp = try nextStamp().get() } catch { return .failure(error) }

        let before = (row.adjectiveBitmap, row.operationalBitmap, row.provenanceBitmap)
        // Replace state field (bits 0-5 of adjective bitmap, raw 18) with 18.
        row.state = .withdrawn
        row.adjectiveBitmap = setStateField(row.adjectiveBitmap, to: 18)
        rows[rowId] = row
        let after = (row.adjectiveBitmap, row.operationalBitmap, row.provenanceBitmap)

        // Matrix update: delta against old vs new bitmaps. Withdraw changes
        // the state field in the adjective bitmap, so both MatrixF (bit-slice)
        // and MatrixO (field-value ordinal) must reflect the new state or
        // downstream bitmap queries will produce stale bucket counts.
        do {
            var f = self.matrixF
            let beforeRowBitmaps = RowBitmaps(
                adjective: before.0,
                operational: before.1,
                provenance: before.2)
            f.applyRow(delta: -1, bitVector: beforeRowBitmaps.bitVector())
            let afterRowBitmaps = RowBitmaps(
                adjective: after.0,
                operational: after.1,
                provenance: after.2)
            f.applyRow(delta: 1, bitVector: afterRowBitmaps.bitVector())
            self.matrixF = f
        }
        matrixO.applyRow(delta: -1,
                          fieldValues: extractFieldValues(adj: before.0,
                                                            op: before.1,
                                                            prov: before.2))
        matrixO.applyRow(delta: 1,
                          fieldValues: extractFieldValues(adj: after.0,
                                                            op: after.1,
                                                            prov: after.2))

        appendAudit(verb: "withdraw", rowId: rowId,
                     before: before,
                     after: after,
                     beforeAnchor: row.latticeAnchor, afterAnchor: row.latticeAnchor,
                     actor: actor, stamp: stamp)

        // Telemetry — off-path cost: single atomic load + branch.
        emitVerbWithdrawCount(ts: ts)

        return .success(())
    }

    // ============================================================
    // § 10.5 — expunge
    // ============================================================

    @discardableResult
    public mutating func expunge(
        rowId: UUID,
        reason: String,
        actor: String = "expunge",
        ts: Double = 0.0
    ) -> Result<(), SubstrateError> {
        guard var row = rows[rowId] else { return .failure(.rowNotFound(rowId)) }
        if row.state == .tombstoned { return .failure(.alreadyTombstoned(rowId)) }
        // S-3 (cookbook § 9.3, § 9.4, § 10.5): an accepted row is never expunged
        // while it is accepted. The expunge path is closed for it; a row that has
        // left accepted (withdraw, supersede, contest, decay) is expunged from its
        // new state.
        if row.state == .accepted {
            return .failure(.invalidStateTransition(
                from: .accepted, to: .tombstoned, verb: "expunge"))
        }
        let stamp: HLC
        do { stamp = try nextStamp().get() } catch { return .failure(error) }

        let before = (row.adjectiveBitmap, row.operationalBitmap, row.provenanceBitmap)
        let wasActive = row.state != .tombstoned
        row.state = .tombstoned
        row.adjectiveBitmap = setStateField(row.adjectiveBitmap, to: 33)
        row.content = nil  // verbatim content set to nil at expunge; bytes are not overwritten
        rows[rowId] = row
        if wasActive { rowCountActive &-= 1 }

        // Matrix decrement: row no longer contributes.
        do {
            var f = self.matrixF
            let beforeRowBitmaps = RowBitmaps(
                adjective: before.0,
                operational: before.1,
                provenance: before.2)
            f.applyRow(delta: -1, bitVector: beforeRowBitmaps.bitVector())
            self.matrixF = f
        }
        matrixO.applyRow(delta: -1,
                          fieldValues: extractFieldValues(adj: before.0,
                                                            op: before.1,
                                                            prov: before.2))

        appendAudit(verb: "expunge", rowId: rowId,
                     before: before,
                     after: (row.adjectiveBitmap, row.operationalBitmap, row.provenanceBitmap),
                     beforeAnchor: row.latticeAnchor, afterAnchor: row.latticeAnchor,
                     actor: actor + ":" + reason, stamp: stamp)

        // Telemetry — off-path cost: single atomic load + branch.
        emitVerbExpungeCount(ts: ts)

        return .success(())
    }

    // MARK: - Internals

    /// Mints the next row id: the estate UUID's high 64 bits (bytes 0-7),
    /// then the counter as a 64-bit big-endian integer (bytes 8-15).
    ///
    /// Why a counter and not `UUID()`: the same verb sequence on the same
    /// estate must yield the same row ids in every port. The audit event id
    /// is a content hash over the row id (AuditGate.contentID), so a random
    /// row id would also make the audit log differ between two replicas
    /// that saw identical verbs. The Rust port allocates the same way
    /// (rust/src/verbs/substrate/substrate_impl.rs `alloc_row_id`), so the ids agree bit for bit.
    ///
    /// Why big-endian: the Rust `RowId(u128)` is big-endian, so the first
    /// increment lands in byte 15 (`...-000000000001`). A little-endian
    /// counter would put it in byte 8 and break parity.
    ///
    /// Why the estate's low 64 bits are dropped: the counter occupies that
    /// half of the id. Estates whose UUIDs share their high 64 bits mint
    /// identical row ids.
    ///
    /// Why `&+=`: Rust uses `wrapping_add`, so the counter wraps at 2^64
    /// in both ports rather than trapping.
    ///
    /// The caller runs this only after every rejection check and the audit
    /// stamp have passed, so a rejected or clock-refused capture consumes no id.
    private mutating func allocRowId() -> UUID {
        let seq = nextRowSeq
        nextRowSeq &+= 1
        var bytes = withUnsafeBytes(of: estateUuid.uuid) { Array($0) }
        let counter = withUnsafeBytes(of: seq.bigEndian) { Array($0) }
        bytes.replaceSubrange(8..<16, with: counter)
        return UUID(uuid: (bytes[0], bytes[1], bytes[2], bytes[3],
                           bytes[4], bytes[5], bytes[6], bytes[7],
                           bytes[8], bytes[9], bytes[10], bytes[11],
                           bytes[12], bytes[13], bytes[14], bytes[15]))
    }

    private mutating func appendAudit(
        verb: String, rowId: UUID,
        before: (Int64, Int64, Int64)?,
        after: (Int64, Int64, Int64),
        beforeAnchor: LatticeAnchor?,
        afterAnchor: LatticeAnchor,
        actor: String,
        stamp: HLC
    ) {
        hlc = stamp
        // Deterministic event identity: SHA-256 over the wire encoding
        // used by AuditGate.contentID, so the same logical event gets the
        // same ID on every replica, enabling G-Set deduplication and
        // federation convergence.
        let eventID = AuditGate.contentID(
            estateUuid: estateUuid, rowId: rowId, hlc: hlc,
            verb: verb, after: after, afterAnchor: afterAnchor)
        let event = AuditEvent(
            eventID: eventID,
            estateUuid: estateUuid,
            rowId: rowId,
            hlc: hlc,
            verb: verb,
            beforeBitmaps: before,
            afterBitmaps: after,
            beforeLatticeAnchor: beforeAnchor,
            afterLatticeAnchor: afterAnchor,
            actor: actor
        )
        auditEvents.append(event)
    }

    /// Forbidden-combination check (§ 9.5 / I-22). Returns nil on
    /// success or the relevant error on failure.
    ///
    /// Delegates to `ForbiddenCombinations.check` — the single
    /// SubstrateLib rule set (I-22 + S-1 + S-2 + S-4) — so the verb
    /// oracle is faithful to the LocusKit mutation path, which
    /// reaches the same check via `RowStateAutomaton.validate`.
    /// `.check` reads only the adjective field; provenance is unused
    /// here, so 0 is faithful.
    private func isLegalRowState(state: RowState,
                                  adjective: Int64,
                                  operational: Int64) -> SubstrateError? {
        let fields = BitmapFields(
            adjective: UInt64(bitPattern: adjective),
            operational: UInt64(bitPattern: operational),
            provenance: 0)
        do {
            try ForbiddenCombinations.check(state: state, fields: fields)
            return nil
        } catch RowStateError.violatesInvariant(let message) {
            return .forbiddenStateCombination(message)
        } catch {
            // `.check` throws only `RowStateError.violatesInvariant`. Any other
            // error is surfaced as a refusal rather than swallowed.
            return .forbiddenStateCombination(String(describing: error))
        }
    }

    private func extractFieldValues(adj: Int64, op: Int64, prov: Int64)
            -> [(field: UInt8, value: UInt8)] {
        // Thin wrapper around RowBitmaps.fieldValues().
        return RowBitmaps(adjective: adj, operational: op, provenance: prov)
            .fieldValues()
    }

    /// Decodes the state field (adjective bits 0-5) of a bitmap.
    /// Returns nil when the raw names no declared RowState. Callers refuse
    /// the write in that case; they never substitute a default state.
    private func extractState(adjective: Int64) -> RowState? {
        let raw = UInt8(adjective & 0x3F)
        return RowState(rawValue: raw)
    }

    private func setStateField(_ bitmap: Int64, to raw: UInt8) -> Int64 {
        // Clear bottom 6 bits, then OR in raw.
        let cleared = bitmap & ~Int64(0x3F)
        return cleared | Int64(raw)
    }
}

// MARK: - Type dependencies
//
// MatrixF, MatrixO, MatrixT, HLC, and Fingerprint256 are imported from
// the sibling SubstrateTypes package. RowStateAutomaton is defined
// locally in this SubstrateLib source directory.

// MARK: - Verb properties (informally verified)
//
//   capture:        creates exactly one row, exactly one audit row,
//                   increments F by row's bit count, increments O
//                   by row's field-pair count.
//   mutate:         delta-symmetric on F (old subtracted, new added)
//                   and O. Not idempotent: a mutate whose new state equals
//                   the current state is refused with invalidStateTransition,
//                   because the § 10 MutationKind/withdraw verb-edge table
//                   (RowStateAutomaton.verbTable) has no self-entry. The § 9
//                   RowVerb lifecycle table, used by AuditGate and estate verbs,
//                   has a .mutate self-entry on .active, .pending, .contested and
//                   .accepted; Substrate.mutate uses § 10 (SPEC § 5.2). A new
//                   state raw that no RowState declares is refused with
//                   forbiddenStateCombination before that check, and the row
//                   is left unchanged.
//   withdraw:       state → withdrawn; no other field changes.
//   expunge:        state → tombstoned; content set to nil; matrices
//                   decremented as if row never existed.
//   recall:         pure function; no mutation; no audit row.
//   propose:        capture with noun_type=proposal → state=pending.
//   associate:      capture with noun_type=association.
//   learn:          capture with noun_type=learned_reference.
//   reanchor:       mutates lattice_anchor only; emits audit; F/O
//                   unchanged at this level (production recomputes
//                   Block 1 of fingerprint and adjusts F/O for
//                   lattice-derived fields).
//   clock refusal:  capture, reanchor, mutate, withdraw and expunge (and
//                   so propose, associate and learn) refuse with
//                   counterExhausted when the HLC has no successor stamp.
//                   A refused verb leaves the Substrate unchanged: no row,
//                   matrix, counter, row id, audit event, HLC or telemetry
//                   change. Precondition errors are reported first.
