import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    /// File a new standalone **tunnel** (graph edge) into the estate.
    ///
    /// `capture` is legal on exactly two nouns — drawer and tunnel
    /// (AriaLexiconLib `Acceptance.swift`). This overload is the tunnel
    /// entry point; the `CaptureFrame` overload in Estate+capture.swift handles drawers.
    ///
    /// A tunnel is otherwise born only as a side effect of the drawer
    /// supersession cascade (`DrawerStore.addDrawerWithCascade`). This standalone
    /// path is byte-identical to the row the cascade writes: it builds a `Tunnel`
    /// with the same all-zero bitmap defaults and files it through
    /// `DrawerStore.addTunnel`, which stamps it through `DrawerStore.stampedTunnel`
    /// and inserts the row. One tunnel shape, two entry points.
    ///
    /// ## Genesis-event treatment
    ///
    /// Drawer capture emits a gated genesis `AuditEvent` (`gatedCaptureBody` →
    /// `AuditGate.admit`). The supersession cascade does **not** emit such
    /// an event for the tunnel it files — `addDrawerWithCascade` stamps the
    /// tunnel through `stampedTunnel` and inserts the row, with no audit
    /// entry, and `DrawerStore.addTunnel` does the same. To stay
    /// byte-identical to what the cascade produces, standalone tunnel capture
    /// files through `addTunnel`, with no genesis event.
    ///
    /// The caller's `now` supplies the tunnel's filed time and telemetry stamps.
    ///
    /// - Parameter frame: tunnel-capture slots. Both endpoints' `wing` and
    ///   `room`, plus `label` and `addedBy`, must be non-empty; throws
    ///   `LocusKitError.invalidContent` otherwise — an edge missing an
    ///   endpoint is not a well-formed tunnel.
    /// - Parameter now: Required instant for `filedAt` and metric/event timestamps.
    /// - Returns: the tunnel as stored, with its generated id and the tier
    ///   `addTunnel` stamped from its endpoint drawers (LOCUSKIT_SPEC §
    ///   FACT_SOURCE_REGRADE, Receiver, The local tunnel writers).
    func capture(_ frame: TunnelCaptureFrame, now: Date) async throws -> Tunnel {
        guard !frame.sourceWing.isEmpty else {
            throw LocusKitError.invalidContent("sourceWing must not be empty")
        }
        guard !frame.sourceRoom.isEmpty else {
            throw LocusKitError.invalidContent("sourceRoom must not be empty")
        }
        guard !frame.targetWing.isEmpty else {
            throw LocusKitError.invalidContent("targetWing must not be empty")
        }
        guard !frame.targetRoom.isEmpty else {
            throw LocusKitError.invalidContent("targetRoom must not be empty")
        }
        guard !frame.label.isEmpty else {
            throw LocusKitError.invalidContent("label must not be empty")
        }
        guard !frame.addedBy.isEmpty else {
            throw LocusKitError.invalidContent("addedBy must not be empty")
        }

        // Encode originClass into bits 6–8 and lifecycle into bits 3–5 of
        // the tunnel operational bitmap. The decoders (`Tunnel.originClass`
        // / `Tunnel.lifecycle` in TunnelOperational.swift) use
        // `BitField.extractField` with the same shift/width, so these
        // writes are the exact inverse. Defaults (`.userExplicit`,
        // `.active` — both raw 0) produce 0, preserving byte-identical
        // all-zero bitmaps for existing callers (spec § 5.6 / cookbook §2.4).
        var opBitmap = BitField.writeField(
            Int64(frame.originClass.rawValue),
            into: 0, shift: 6, width: 3
        )
        opBitmap = BitField.writeField(
            Int64(frame.lifecycle.rawValue),
            into: opBitmap, shift: 3, width: 3
        )
        let tunnel = Tunnel(
            id: UUID().uuidString,
            sourceWing: frame.sourceWing,
            sourceRoom: frame.sourceRoom,
            sourceDrawerId: frame.sourceDrawerId,
            targetWing: frame.targetWing,
            targetRoom: frame.targetRoom,
            targetDrawerId: frame.targetDrawerId,
            label: frame.label,
            kind: frame.kind,
            operationalBitmap: opBitmap,
            addedBy: frame.addedBy,
            filedAt: now
        )
        let stored = try await store.addTunnel(tunnel)
        // Notify the topology worker that a tunnel was captured in this estate.
        // NounType.tunnel.rawValue = 1 (wire-stable per SubstrateTypes/NounType.swift).
        Intellectus.report(.event(
            kind: .capture,
            nounType: Int(NounType.tunnel.rawValue),
            rowID: stored.id,
            estate: estateUUID.uuidString,
            ts: now.timeIntervalSince1970
        ))
        return stored
    }

    /// Review a `.proposed` tunnel: accept → `.active`, reject → `.withdrawn`.
    /// Estate-level surface over `DrawerStore.respondToTunnel` — the review
    /// verb the ARIA `moot_review_tunnel` tool and the dreaming pipeline call.
    /// See the store method for the lifecycle guard and audit contract.
    func respondToTunnel(
        id: String,
        accept: Bool,
        changedBy: String,
        reason: String? = nil,
        now: Date
    ) async throws {
        try await store.respondToTunnel(
            id: id, accept: accept, changedBy: changedBy, reason: reason, now: now)
    }

    /// Internal test peek used to verify a captured tunnel after a verb
    /// call. Mirrors `_peekDrawer`. Internal so `@testable import LocusKit`
    /// reaches it; production callers do not.
    internal func _peekTunnel(id: String) async throws -> Tunnel? {
        try await store.getTunnel(id: id)
    }

    /// Internal test helper: non-tombstoned tunnels from a source wing/room
    /// (delegates to `DrawerStore.tunnelsFrom`).
    internal func _tunnelsFrom(wing: String, room: String) async throws -> [Tunnel] {
        try await store.tunnelsFrom(wing: wing, room: room)
    }

    /// Internal test helper: non-tombstoned tunnels to a target wing
    /// (delegates to `DrawerStore.tunnelsTo`).
    internal func _tunnelsTo(wing: String) async throws -> [Tunnel] {
        try await store.tunnelsTo(wing: wing)
    }
}
