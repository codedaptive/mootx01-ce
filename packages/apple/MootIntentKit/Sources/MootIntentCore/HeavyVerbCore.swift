import Foundation
import ServingLib

// MARK: - Heavy-verb core
//
// Identifier-free execution and progress plumbing for the four heavy ARIA
// verbs. This file is kit-floor, free of OS 27-only APIs, and testable on a
// macOS 26 host. The platform surface that presents long-running, cancellable
// work lives in a separate layer built on this core, @available 27.
//
// Verb semantics, per the dispatcher's cancellation table:
//   - reindex        → moot_reindex starts the encode sweep detached in the
//                      server, and rebuilds derived signals before it returns.
//                      moot_drain_status is the progress feed, gated on the
//                      corpus_encode lane. Cancel = stop watching; the client
//                      does not cancel the detached sweep.
//   - palace import  → moot_palace_import BLOCKS until done; the four import
//                      guards (tombstone/dedup/sensitivity floor/tunnel
//                      signature) are applied inside the call. Cancel =
//                      abandon the wait; the substrate call is not cancelled
//                      and applies its guards to completion on its own.
//                      Progress feed: drain status (encode queue).
//   - vault import   → moot_vault_import, same blocking/guard/cancel shape.
//   - dream          → moot_dream BLOCKS (accelerator rebuild + one dreaming
//                      cycle). Cancel = abandon the wait, same rationale.

/// One drain lane's snapshot from `moot_drain_status`, read from the envelope's
/// `structuredContent`. The wire carries no in-flight count, so none is modelled:
/// a lane is either draining or idle, and `pending` is the whole outstanding count.
public struct DrainSnapshot: Sendable, Equatable {
    public let name: String
    public let isDraining: Bool
    public let pending: Int

    public init(name: String, isDraining: Bool, pending: Int) {
        self.name = name
        self.isDraining = isDraining
        self.pending = pending
    }
}

public enum HeavyVerbCore {

    // MARK: verbs

    /// Starts a reindex and returns the tool's text. The estate-wide encode sweep
    /// is single-flight inside `ToolDispatcher.startReindex`, but the v2 path
    /// discards that outcome, so a second call's text is the derived-signal
    /// rebuild receipt and does not report that a sweep is already running.
    public static func startReindex(caller: any MootToolCalling) async throws -> String {
        try await call("moot_reindex", [:], caller: caller)
    }

    public static func importPalace(
        path: String, background: Bool, caller: any MootToolCalling
    ) async throws -> String {
        try await call("moot_palace_import", [
            "palace_path": .string(path),
            "mode": .string(background ? "background" : "foreground"),
        ], caller: caller)
    }

    public static func importVault(
        path: String, background: Bool, caller: any MootToolCalling
    ) async throws -> String {
        try await call("moot_vault_import", [
            "vaultPath": .string(path),
            "mode": .string(background ? "background" : "foreground"),
        ], caller: caller)
    }

    public static func dream(caller: any MootToolCalling) async throws -> String {
        try await call("moot_dream", [:], caller: caller)
    }

    private static func call(
        _ tool: String, _ args: [String: JSONValue], caller: any MootToolCalling
    ) async throws -> String {
        let result = await caller.callTool(tool, arguments: args)
        try result.throwIfFailed()
        return result.text
    }

    // MARK: progress feed

    /// Snapshot the drain lanes (the progress feed for every heavy verb). Reads
    /// the envelope's `structuredContent`, never the compact text line, which is
    /// for people and carries no lane data a parser should depend on.
    public static func drainSnapshots(caller: any MootToolCalling) async -> [DrainSnapshot] {
        let result = await caller.callTool("moot_drain_status", arguments: [:])
        // A transport or not-sent failure answers `[]` here, as a refusal does. This is a progress
        // poll, and the verb call that started the work is the one that throws.
        guard !result.isError else { return [] }
        return parseDrainStatus(result.structured)
    }

    /// Parse the `structuredContent` of a `moot_drain_status` result. The server
    /// sends one entry per lane under `data.drains`, each with a string `name`, a
    /// string `state` of "draining" or "idle", and an integer `pending`; `detail`
    /// and `rejected` are optional and not read here. A missing structured block,
    /// a lane with no integer `pending`, a negative `pending`, or a `state` other
    /// than the two known values drops that lane alone: the lanes around it are
    /// kept, so one malformed entry cannot hide the rest of the feed. Pure, testable.
    public static func parseDrainStatus(_ structured: JSONValue?) -> [DrainSnapshot] {
        guard case .object(let root)? = structured,
              case .object(let data)? = root["data"],
              case .array(let lanes)? = data["drains"] else { return [] }
        return lanes.compactMap(snapshot(from:))
    }

    /// One lane entry, or nil when any field the feed relies on is absent or invalid.
    private static func snapshot(from lane: JSONValue) -> DrainSnapshot? {
        guard case .object(let fields) = lane,
              case .string(let name)? = fields["name"],
              case .string(let state)? = fields["state"],
              case .integer(let count)? = fields["pending"],
              count >= 0,
              let pending = Int(exactly: count) else { return nil }
        // A state outside the two the server defines is not guessed at: the lane is
        // dropped rather than reported as idle, which would understate outstanding work.
        guard state == "draining" || state == "idle" else { return nil }
        return DrainSnapshot(name: name, isDraining: state == "draining", pending: pending)
    }

    /// The drain lanes that gate the heavy-verb progress count, by lane name.
    /// An allow-list, not a deny-list: a lane this set does not name contributes
    /// nothing, so a derived-signal lane the server adds later cannot hold a
    /// Progress object open by default. The set holds `corpus_encode` alone. That
    /// name mirrors `DrainStatus.corpusEncodeName` in GeniusLocusKit, which
    /// MootIntentCore cannot import, so a rename there must be made here too.
    /// `corpus_encode` is the one lane the heavy verbs (reindex, palace and vault
    /// import) queue and drain. `dreaming` is excluded on purpose: the dreamer
    /// pays that debt out of band, and the dream verb blocks inside one tool call,
    /// so the verb returning is its completion.
    private static let gatingDrainLanes: Set<String> = ["corpus_encode"]

    /// Outstanding work on the gating lanes (see `gatingDrainLanes`): the number a
    /// Progress object counts down. A gating lane contributes its pending count. A
    /// draining gating lane whose pending count is zero still contributes one,
    /// because the server reports it is working and the feed must not read as
    /// settled while it is still busy. An idle gating lane with nothing pending
    /// contributes zero. Every other lane contributes zero whatever its state or
    /// pending count.
    public static func outstandingWork(_ snapshots: [DrainSnapshot]) -> Int {
        snapshots.filter { gatingDrainLanes.contains($0.name) }.reduce(0) { total, lane in
            total + (lane.pending > 0 ? lane.pending : (lane.isDraining ? 1 : 0))
        }
    }
}
