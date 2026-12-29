// Over 150 lines: the stored properties, the designated init and the methods that use the private status lock or set the private(set) estates (setStatus, discard, disqualify, releaseRows) stay in the class body; moving them would mean widening that access.
import Foundation
import SubstrateTypes
import OSLog
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

/// Concrete COW branch backed by a fresh in-memory `LocusKit.Estate`.
///
/// At derivation time, each row from the parent estate is re-captured
/// into this branch estate; those branch-estate IDs are recorded in
/// `snapshotIDs`. Rows captured after derivation are "new in branch"
/// (IDs absent from `snapshotIDs`). The parent estate is never written
/// to from this class — GLK SPEC invariant I-7.
///
/// ## Concurrency design
///
/// `final class @unchecked Sendable` is used deliberately:
/// - `BranchHandle` declares `status: BranchStatus { get }` as
///   synchronous. An `actor` would require `await` at every call site,
///   which contradicts the protocol shape. `OSAllocatedUnfairLock`
///   provides thread-safe status mutation without actor overhead
///   (available macOS 13+, target 15+).
/// - `branchEstate` and `parentEstate` are `LocusKit.Estate` actors
///   and are intrinsically thread-safe.
/// - `snapshotIDs` is written in `init` and cleared on a terminal transition.
///   No lock guards it: the coordinator serializes terminal transitions against reads.
final class EstateBranch: BranchHandle, @unchecked Sendable {

    // MARK: - BranchHandle

    let branchID: BranchID
    let name: String

    /// Synchronous status read — backed by a lock so any concurrency
    /// domain can read this without `await`.
    var status: BranchStatus { _statusLock.withLock { $0.status } }

    /// The reason recorded by `disqualify(reason:)`, or nil. Read under the
    /// same lock as `status`, so the pair never comes from different moments.
    var disqualificationReason: String? { _statusLock.withLock { $0.disqualificationReason } }

    /// True while a disqualification reason is recorded. Derived, not stored.
    var isDisqualified: Bool { disqualificationReason != nil }

    let lineageDepth: Int

    // MARK: - Internal (accessible within GeniusLocusKit module)

    /// The in-memory estate that owns this branch's rows. Exposed
    /// internally so `glkDeriveBranch(name:fromBranch:now:)` can derive a
    /// child branch by reading rows from this estate.
    ///
    /// `private(set) var` (not `let`) so a terminal transition can release
    /// the heavy copied rows via `releaseRows(now:)` — swapping in a fresh empty
    /// estate to free the O(rows) content while the O(1) status shell is
    /// retained in the coordinator registry. Only mutated on terminal
    /// transition (discard / promote / merge), which the coordinator
    /// serializes and which never races an in-flight read of a still-active
    /// branch (terminal branches are not recalled).
    private(set) var branchEstate: LocusKit.Estate

    /// The parent estate this branch was derived from. Used by
    /// `compareToParent` and the E-2 promotion/merge-target check. Never
    /// written to (GLK SPEC I-7).
    ///
    /// `private(set) var` (not `let`) so a terminal transition can release it
    /// via `releaseRows(now:)`. A branch-of-branch's `parentEstate` references its
    /// parent branch's `branchEstate` actor; without releasing it, a terminal
    /// child keeps that whole parent estate alive — the derive→discard
    /// memory-exhaustion vector the active-branch quota is meant to close. Only
    /// read on Active branches (compareToParent / promotion validation), which
    /// the coordinator serializes strictly before any terminal transition.
    private(set) var parentEstate: LocusKit.Estate

    /// Branch-estate IDs of rows copied from the parent at derivation.
    /// Any ID NOT in this set was captured after derivation and is
    /// therefore "new in branch." Cleared by `releaseRows(now:)` on a terminal
    /// transition (the snapshot is only meaningful while the branch can be
    /// promoted/merged, which terminal branches cannot).
    private(set) var snapshotIDs: Set<DrawerID>

    // MARK: - Private

    /// The lifecycle state guarded by `_statusLock`. Callers reach it through
    /// `status` and `disqualificationReason`, never directly.
    private struct LifecycleState: Sendable {
        var status: BranchStatus
        var disqualificationReason: String?
    }

    /// Lock protecting the lifecycle state: `status` and the disqualification
    /// marker. Both sit under one lock so a reader never sees a status and a
    /// reason from different moments, such as `.discarded` with a reason still
    /// set. `OSAllocatedUnfairLock` stores the protected value inside itself,
    /// avoiding a separate property that could be read without acquiring the lock.
    ///
    /// The marker is the reason string itself. It is not a Bool and not a
    /// `BranchStatus` case: a new case would break every exhaustive switch over
    /// `BranchStatus`. A bitmap bit beside a reason string would be two fields
    /// that can disagree. EstateBranch is not persisted, so no bitmap is needed.
    private let _statusLock = OSAllocatedUnfairLock<LifecycleState>(
        initialState: LifecycleState(status: .active, disqualificationReason: nil))

    // MARK: - Init

    /// Create a new branch estate, copying `snapshotRows` into it.
    ///
    /// Each parent row is re-captured (a new ID is minted for each);
    /// the resulting branch-estate IDs populate `snapshotIDs`. Rows
    /// captured by callers after init are "new in branch."
    ///
    /// - Parameters:
    ///   - name: Human-readable label for this branch.
    ///   - parentEstate: The estate this branch was derived from.
    ///   - snapshotRows: Rows recalled from the parent at derivation time.
    ///   - lineageDepth: Generation depth (1 = direct child of an estate).
    ///   - now: The snapshot filing instant; each copy keeps its source `eventTime`.
    init(
        name: String,
        parentEstate: LocusKit.Estate,
        snapshotRows: [Drawer],
        lineageDepth: Int,
        now: Date
    ) async throws {
        self.branchID = UUID()
        self.name = name
        self.parentEstate = parentEstate
        self.lineageDepth = lineageDepth

        // A fresh in-memory estate per branch keeps each branch's rows
        // fully isolated. The estateID is a new UUID; the owner
        // identifier encodes the branchID for traceability in logs.
        // The branch estate opens non-federating: no Ed25519 identity is
        // minted, no key store is contacted in either direction, and
        // `issueGrant` throws `invalidManifest` for the estate's lifetime.
        // A branch is ephemeral scratch that never issues a federation
        // grant, so the identity step would only spend a keypair per
        // derive/discard cycle; `federate: false` is passed explicitly
        // rather than inherited from the parameter's default, so the
        // posture is visible here.
        let branchID = self.branchID
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let credentials = OwnerCredentials(ownerIdentifier: "branch-\(branchID.uuidString)")
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let estate = try await LocusKit.Estate.open(storage: storage, owner: credentials, federate: false, now: now)
        await estate.installFactDerivationAcceptanceSource(GLKFactDerivationAcceptanceSource(storage: storage))
        self.branchEstate = estate

        // Copy each parent row into the branch estate. The branch-estate
        // IDs (not the parent IDs) are what snapshotIDs tracks, because
        // the parent IDs are not accessible after derivation without
        // re-querying the parent. compareToParent compares current branch
        // IDs against snapshotIDs to detect "new in branch" rows.
        //
        // Resolve parentNodeId → (wing, room) display names once for
        // the whole batch. Wing and room are not stored on Drawer; both
        // are recovered from the node tree via resolveNodeNames.
        //
        // Wing integrity: wing is a grant/federation boundary.
        // All security/placement/lifecycle fields are preserved so a
        // branch snapshot is a faithful copy of the parent's estate state.
        // lineageID is intentionally NOT preserved — branch promotion is
        // copy semantics, not move semantics; a new lineage prevents
        // unintended supersession cascades across estate boundaries.
        let parentNodeIds = Array(Set(snapshotRows.map(\.parentNodeId)))
        let nodeNames = try await parentEstate.resolveNodeNames(parentNodeIds: parentNodeIds)
        var ids = Set<DrawerID>()
        for row in snapshotRows {
            let names = nodeNames[row.parentNodeId]
            let wingName = names?.wing       // nil → CaptureFrame defaults to defaultWing()
            let roomName = names?.room ?? ""
            let frame = CaptureFrame(
                content: row.content,
                channel: row.captureChannel,
                room: roomName,
                latticeAnchor: LatticeAnchor(
                    udcCode: row.udcCode,
                    udcFacets: row.udcFacets,
                    wikidataQID: row.wikidataQID,
                    wikidataQidsSecondary: row.wikidataQidsSecondary
                ),
                addedBy: row.addedBy,
                embeddingModelID: row.embeddingModelID,
                sensitivity: row.adjectiveSensitivity,
                kind: row.contentKind,
                provenanceChannel: row.channel,
                sourceType: row.sourceType,
                provenanceSensitivity: Sensitivity.failClosed(provenance: row.provenance),
                confirmation: row.confirmation,
                confidence: row.confidence,
                eventTime: row.eventTime,
                // The feature region plus the vault-class bit 30: a copy of a
                // vault drawer stays vault-class (LOCUSKIT_SPEC § bit 30).
                featureFlags: row.captureFeatureFlags,
                exportability: row.exportability,
                wing: wingName,
                // Subject carries over: promotion copies identical content,
                // so the source drawer's subject stays true. The capture
                // verb restamps pipeline/at (a carried subject re-enters as
                // a fresh assertion); a source without one stays debt.
                subject: row.subject
            )
            let stored = try await estate.capture(frame, now: now)
            ids.insert(stored.id)
        }
        self.snapshotIDs = ids
    }

    // MARK: - Internal status transition

    /// Transition the branch to a terminal status.
    ///
    /// Called by `glkPromoteBranch` and `glkMergeDrawers` on the GLK
    /// verb surface to signal promotion or merge completion. Using a
    /// dedicated method keeps `_statusLock` private while allowing
    /// module-level callers to drive the lifecycle.
    func setStatus(_ newStatus: BranchStatus) {
        _statusLock.withLock { $0.status = newStatus }
    }

    // MARK: - BranchHandle conformance

    /// Transition the branch to `.discarded`, clear any disqualification
    /// marker, and release its heavy row store. Status and marker change in
    /// one critical section, so no reader sees a discarded branch that still
    /// reports a reason. The coordinator keeps the status shell so a promote
    /// or merge aimed at a discarded branch is still refused as
    /// `branchNotActive` (CognitionKit C-5). The O(rows) copied content is
    /// freed; no caller reads a discarded branch's rows. The sentinel estates
    /// that replace the released rows are stamped with the caller's `now`.
    func discard(now: Date) async throws {
        _statusLock.withLock {
            $0.status = .discarded
            $0.disqualificationReason = nil
        }
        try await releaseRows(now: now)
        GLKLog.kit.debug("EstateBranch '\(self.name, privacy: .public)' discarded")
    }

    /// Record a disqualification marker on an active branch.
    ///
    /// All four preconditions are checked inside one lock acquisition, in the
    /// order the protocol documents. A concurrent `discard(now:)` therefore cannot
    /// slip between the status check and the write. A refused call leaves the
    /// branch unchanged.
    func disqualify(reason: String) async throws {
        try _statusLock.withLock { state in
            guard state.status == .active else {
                throw GeniusLocusKitError.branchNotActive(branchID: branchID, status: state.status)
            }
            // The stored value is the caller's text, verbatim. Trimming is only
            // for this emptiness test: a whitespace-only reason says nothing.
            guard !reason.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
                throw GeniusLocusKitError.emptyDisqualificationReason(branchID: branchID)
            }
            // Keep the first reason. It records why the branch was refused, so a
            // later call must not replace it with a different explanation.
            if let existing = state.disqualificationReason {
                throw GeniusLocusKitError.branchDisqualified(branchID: branchID, reason: existing)
            }
            state.disqualificationReason = reason
        }
    }

    /// Drop the branch estate's copied rows, replacing it with a fresh empty
    /// estate and clearing the snapshot set. Called on every terminal
    /// transition (discard / promote / merge) after any work that needs the
    /// rows has completed. Reduces a terminal branch to an O(1) status shell.
    /// `now` is the instant both sentinel estates are created and opened at.
    func releaseRows(now: Date) async throws {
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let credentials = OwnerCredentials(
            ownerIdentifier: "branch-\(branchID.uuidString)-released")
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        // Non-federating, like the branch estate it replaces: a released
        // shell never issues a grant.
        let empty = try await LocusKit.Estate.open(storage: storage, owner: credentials, federate: false, now: now)
        await empty.installFactDerivationAcceptanceSource(GLKFactDerivationAcceptanceSource(storage: storage))
        self.branchEstate = empty
        self.snapshotIDs = []
        // Also drop the reference to the parent estate. A branch-of-branch's
        // parentEstate is its parent branch's branchEstate actor; without this,
        // a terminal child keeps that whole parent estate alive (the
        // derive→discard memory-exhaustion vector). parentEstate is only read on
        // Active branches, strictly before this terminal transition, so an empty
        // sentinel is safe.
        let parentConfig = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let parentStorage = InMemoryStorage(configuration: parentConfig)
        let parentCredentials = OwnerCredentials(
            ownerIdentifier: "branch-\(branchID.uuidString)-parent-released")
        _ = try await LocusKit.Estate.create(storage: parentStorage, owner: parentCredentials, now: now)
        let parent = try await LocusKit.Estate.open(
            storage: parentStorage, owner: parentCredentials, federate: false, now: now)
        await parent.installFactDerivationAcceptanceSource(GLKFactDerivationAcceptanceSource(storage: parentStorage))
        self.parentEstate = parent
    }
}
