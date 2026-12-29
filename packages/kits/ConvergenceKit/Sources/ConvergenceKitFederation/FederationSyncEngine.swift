// FederationSyncEngine.swift
//
// Substrate-native CRDT exchange (paper section 9): the public engine wrapper
// (`FederationSyncEngine`): the lifecycle gate and the pairing entry points.
// It hands the work to `FederationStateActor`; the state is in
// FederationStateActor.swift and FederationStateActor+*.swift.

import Foundation
import ConvergenceKit
import PersistenceKit

public final class FederationSyncEngine: SyncEngine, Sendable {
    /// The Federation durable outbox side table. `enable` declares it on the
    /// storage it is given; a consumer passes this name as the `table:`
    /// argument of `FedOutboxStore` calls, such as
    /// `FedOutboxStore.deleteEntries(tableName:rowKeys:in:table:)`.
    public static let outboxTable = "_fed_outbox"

    /// Permanent outbound fences, declared by `enable` on its storage instance.
    /// Pass this name to `OutboundFenceStore.fenceEntries` in the erasure transaction.
    public static let outboundFenceTable = "_fed_outbound_fence"

    /// The Federation schema-skew hold side table. `enable` declares it on the
    /// storage it is given; a consumer passes this name as the `sideTable:`
    /// argument of `PendingSkewQueue` calls, such as
    /// `PendingSkewQueue.deleteEntries(tableName:rowKeys:in:sideTable:)`.
    public static let pendingSkewTable = "_fed_pending_skew"

    let stateActor: FederationStateActor
    /// Shared by every peer; handed to the state actor at `enable()`.
    let relay: any Relay
    /// Runs enable and disable one at a time, in arrival order; the last call that takes
    /// effect decides the state, and an enable on an enabled engine throws alreadyEnabled.
    ///
    /// A call queued behind a disable waits as long as that disable does, and disable
    /// waits for its outbound observers to finish recording, including one suspended in
    /// the manifest's outbound authorizer. Code that enable or disable awaits, that
    /// authorizer included, must not call enable or disable on the same engine: it would
    /// wait on its own turn. Pairing is not gated.
    let lifecycleGate = LifecycleGate()

    /// Create an engine over `relay`. Engines that pair in-process must share
    /// one relay; production supplies a hosted or LAN conformer.
    ///
    /// - Parameter relay: The relay this engine uses for all send and drain
    ///   operations. Defaults to a private `FederationRelay`, for single-engine
    ///   setups and tests that do not pair.
    public init(relay: any Relay = FederationRelay()) {
        self.relay = relay
        self.stateActor = FederationStateActor()
    }

    /// Takes effect in its turn of `lifecycleGate`, after every enable or disable that arrived at the gate before it.
    public func enable(manifest: SyncManifest, storage: any Storage) async throws {
        try await lifecycleGate.withTurn {
            try await stateActor.enable(manifest: manifest, storage: storage, relay: relay)
        }
    }

    /// Disables in its turn of `lifecycleGate`, after every enable or disable that arrived at the gate before it.
    public func disable() async throws {
        await lifecycleGate.withTurn { await stateActor.disable() }
    }

    public func push() async throws -> SyncReceipt {
        try await stateActor.push()
    }

    public func pull() async throws -> SyncReceipt {
        try await stateActor.pull()
    }

    public func subscribe() -> AsyncStream<SyncEvent> {
        let (stream, continuation) = AsyncStream<SyncEvent>.makeStream(bufferingPolicy: .bufferingOldest(256))
        let task = Task { await stateActor.attachSubscriber(continuation) }
        continuation.onTermination = { _ in task.cancel() }
        return stream
    }

    public var state: SyncState {
        get async { await stateActor.currentState }
    }

    /// Pair with a peer engine through a signed Ed25519 handshake.
    ///
    /// Each side verifies the other's signature over the canonical proposal
    /// bytes (proposerPublicKey || seed || dimension || nonce). A bad proposer
    /// signature throws `SyncError.authenticationFailed` before anything is
    /// registered. A bad acceptance signature or echoed family throws the same
    /// error after the accepter has registered the proposer; the proposer
    /// registers nothing.
    ///
    /// On success both sides persist the peer to `_fed_peers`, so the pairing
    /// survives a restart. Both engines must share the relay given at
    /// `init(relay:)`.
    public func pair(with peer: FederationSyncEngine, family: HyperplaneFamilySpec) async throws {
        try await stateActor.pair(with: peer.stateActor, family: family)
    }

    /// Accept a pairing proposal from a remote proposer.
    ///
    /// Verifies the proposer's Ed25519 signature over the canonical proposal
    /// bytes, signs the same bytes with the local key, persists the proposer
    /// as a peer, and returns the acceptance for the proposer to verify. This
    /// is the accepter leg of the handshake; `pair(with:family:)` drives both
    /// legs in-process.
    ///
    /// - Parameters:
    ///   - proposal: The proposal sent by the remote engine.
    ///   - proposerSignature: Ed25519 signature the proposer computed over
    ///     `proposalSigningBytes(proposal)`.
    /// - Returns: A signed acceptance carrying the local public key and family.
    /// - Throws: `SyncError.authenticationFailed` if signature verification fails.
    public func acceptPairingProposal(
        _ proposal: PairingProposal,
        proposerSignature: Data
    ) async throws -> PairingAcceptance {
        try await stateActor.acceptProposal(proposal, proposerSignature: proposerSignature)
    }

    public var identity: LocalIdentity {
        get async { await stateActor.localIdentity }
    }
}
