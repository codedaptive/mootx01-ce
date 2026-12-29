// FederationStateActor.swift
//
// The FederationStateActor declaration: stored properties, nested types
// and deinit. Its methods are in the FederationStateActor+*.swift files.

import Foundation
import ConvergenceKit
import PersistenceKit
// Do not reimplement substrate math: SubstrateTypes, SubstrateKernel and
// SubstrateML carry the conformance-gated primitives
// (docs/engineering/HARNESS_REFERENCE.md).
import SubstrateTypes

// MARK: - FederationStateActor

package actor FederationStateActor {
    // Placeholder until enable() runs loadOrMintIdentity(storage:). Its key is
    // ephemeral and does not match the persisted estate identity (I-8).
    var localIdentity: LocalIdentity = LocalIdentity()
    var manifest: SyncManifest?
    var storage: (any Storage)?
    var isEnabled: Bool = false
    var lastPushAt: Date?
    var lastPullAt: Date?
    var observerTasks: [Task<Void, Never>] = []
    var subscribers: [AsyncStream<SyncEvent>.Continuation] = []
    var peers: [PairedPeer] = []
    var hlcGenerator = HLCGenerator(nodeID: Int32.random(in: 1...0x0F))
    /// Set by enable(); nil after disable(). push and pull gate on it.
    var relay: (any Relay)?

    /// Whether this enable may purge CloudKit's parked `_ck_outbox` entries
    /// after a tombstone (CONVERGENCEKIT_SPEC B-9, B-12). `_ck_outbox` is
    /// CloudKit's side table, not Federation's, so the purge first attaches
    /// `CKSideSchema`'s declaration read-only on this storage.
    enum CloudKitOutboxAttachment {
        /// Not yet attached in this enable. Each tombstone reads the CloudKit
        /// ledger version; a 0 (no CloudKit side schema) is not cached,
        /// because a CloudKit engine on the same storage may create it later.
        case unprobed
        /// One `openExisting` is running for this enable's storage. Every
        /// tombstone that reaches the purge meanwhile awaits this task
        /// instead of attaching again.
        case attaching(Task<CloudKitOutboxAttachOutcome, any Error>)
        /// `openExisting` accepted `CKSideSchema`'s declaration; the purge runs.
        case attached
        case cannotAttach
    }

    /// What one `openExisting` of `CKSideSchema` concluded.
    enum CloudKitOutboxAttachOutcome: Sendable {
        case attached
        case cannotAttach
    }

    /// The attach state of the current enable's storage. Reset to `.unprobed`
    /// at the start of every `enable` (skew replay applies tombstones before
    /// the enable completes) and on `disable`.
    var cloudKitOutboxAttachment: CloudKitOutboxAttachment = .unprobed

    /// Counts enables and disables. `enable` and `pull` capture it beside
    /// their storage handle and pass it to `applyInbound`. Because the actor
    /// is reentrant, a pull can still be applying records after `disable`
    /// and a new `enable` on another storage. The purge reads and writes
    /// `cloudKitOutboxAttachment` only while the captured value is still
    /// current, so a pull from an ended enable never marks the new storage
    /// attached or unattachable, and never purges on the strength of it.
    var cloudKitOutboxGeneration: UInt64 = 0

    /// Cancels observation without awaiting when released without `disable()`.
    deinit {
        for task in observerTasks { task.cancel() }
    }

    /// A peer registered by the signed handshake. `publicKey` is the remote
    /// estate's 32-byte Ed25519 key; `family` is the agreed hyperplane family.
    /// Both persist to `_fed_peers`.
    struct PairedPeer {
        let publicKey: Data
        let family: HyperplaneFamilySpec
    }
}
