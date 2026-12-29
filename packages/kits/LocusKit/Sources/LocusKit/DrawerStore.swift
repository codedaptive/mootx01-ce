// DrawerStore.swift
//
// Storage for the MemPalace surface, backed by PersistenceKit. The store
// is built on PersistenceKit's Storage protocol, and two things follow for
// the type, which is spread over this file and its DrawerStore+*.swift
// extensions:
//
//   1. Every storage-touching method is async. The store is driven by a long-lived
//      agent (the MCP-server waiter) that fields concurrent
//      operations across many tables; a synchronous, blocking store
//      would serialize that waiter. async on Storage lets the
//      backend actor interleave, while PersistenceKit's transaction
//      boundary still gives per-operation atomicity where the audit
//      discipline requires it.
//
//   2. The schema, the append-only audit triggers, and the bit-range
//      functional indices live in LocusKitSchema as PersistenceKit
//      primitives. No part of the type issues CREATE TABLE, CREATE INDEX,
//      ALTER TABLE, or CREATE TRIGGER text or makes raw sqlite3 calls.
//
// DrawerStore is an actor: the actor, not the caller, owns its concurrency.
// Per-operation atomicity for the mutate-plus-audit paths uses
// storage.transaction, which acquires the write lock for the duration of
// the closure.
//
// This file passes 150 lines because the type's stored properties and its
// designated `init` (95 lines with its doc), which stay in the actor body,
// sit under this header and the imports; the init is not split under the
// small-files conversion's no-logic-change rule.
//
// Date columns are TEXT ISO8601 (PersistenceKit maps .timestamp to TEXT,
// per the MOOTx01 fleet rule). Capture paths thread the caller's `now` for
// stored timestamps and observer writes. Some other entry points retain
// wall-clock defaults; duration-only telemetry reads its own clock.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes
import PersistenceKit

public actor DrawerStore {

    let storage: any Storage
    var sourceMutationObserver: (any DrawerSourceMutationObserver)?
    /// The optional source snapshotted by derivation filters and status counts.
    var factDerivationAcceptanceSource: (any FactDerivationAcceptanceSource)?

    /// The HLC clock this store stamps audit events with: the estate's
    /// clock (`EstateClock.shared(estateText:)`), shared with the inbound
    /// seam and the upgrade backfills, so all of the estate's audit stamps
    /// come from one generator. A `nil` argument to `init` means "I am top":
    /// the shared clock is seeded from the open's `now` (a standalone LocusKit
    /// estate); a supplied generator means "I am a holder, stamped by GLK's
    /// one estate-wide maker": the shared clock takes the injected node and
    /// advances to at least its state (`EstateClock.install`). An
    /// estate with no stored `estate_uuid` gets a clock of its own. Every
    /// audit stamp the store draws itself comes from it (reanchor's node rows
    /// are stamped by their own `NodeStore` clock); an event a caller appends
    /// carries the caller's stamp (callers draw it with `drawAuditStamp`). A
    /// write draws its stamps before it appends, so a refused write draws one
    /// that is never appended, and a re-grade reserves its event count plus a
    /// margin of `regradeStampMargin`, the unused rest also never appended;
    /// `drawAuditStamp` draws one per call.
    let hlc: EstateClock

    /// The write-gate vocabulary for this estate, validated and frozen once
    /// at open. Every gated write is admitted against it; it never changes
    /// after init.
    let vocabulary: Vocabulary

    /// This estate's uuid, read from the manifest once at open and held
    /// for stamping audit events. The manifest stores it as a string;
    /// it is parsed to a UUID here so the write path never re-parses.
    let estateUuid: UUID

    public init(
        storage: any Storage, hlc: HLCGenerator? = nil, frozen: Bool = false, now: Date
    ) async throws {
        self.storage = storage
        let created = try await LocusKitSchema.openCurrent(storage, frozen: frozen)
        try await Self.attachSideDeclarations(storage: storage, fresh: created)
        switch LocusKitVocabulary.frozen() {
        case .success(let v): self.vocabulary = v
        case .failure(let e):
            throw LocusKitError.invalidContent(
                "LocusKit vocabulary failed to freeze: \(e)")
        }
        if !frozen { try await Self.populateV1ManifestDefaults(storage: storage, now: now) }
        let identity = try await Self.classifyEstateUuid(storage: storage)
        switch identity {
        case .present(let uuid, _):
            self.estateUuid = uuid
        case .absent:
            if frozen { throw LocusKitError.databaseUnavailable("frozen estate has no persisted identity") }
            self.estateUuid = UUID()
        }
        switch (identity, hlc) {
        case (.present(_, let rawText), let injected?):
            self.hlc = EstateClock.install(estateText: rawText, generator: injected)
            return
        case (.present(_, let rawText), nil):
            self.hlc = EstateClock.shared(estateText: rawText)
        case (.absent, let injected?):
            self.hlc = EstateClock(generator: injected)
            return
        case (.absent, nil):
            self.hlc = EstateClock(generator: HLCGenerator(nodeID: 0))
        }
        _ = try self.hlc.stamp(now: EpochMillis.from(now))
    }
}
