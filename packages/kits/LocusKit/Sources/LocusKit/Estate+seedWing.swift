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
    // MARK: - seedWing

    /// Seed one wing's hint memory at estate provision time.
    ///
    /// Called by GeniusLocusKit's `provision()` for each of the seven default
    /// wings. Files a single drawer at `AI_Charter_Hint` room
    /// in `wingName` with the supplied `hintText` as its content.
    ///
    /// The hint memory is a NORMAL drawer: embedded using the caller-supplied
    /// embedding model, recallable like any other drawer, user-deletable.
    /// (`seedWing` performs the covered row write only. GeniusLocusKit's
    /// `seedDefaultWings` then indexes each hint inline through the encode path,
    /// which is what delivers the indexing and recallability.)
    ///
    /// Note: `capture(_:now:)` also supports an explicit wing via `CaptureFrame.wing`.
    /// `seedWing` is the estate-init path; per-drawer wing targeting at capture time
    /// is the caller-opt-in path.
    ///
    /// Design:
    /// - Wing names are nodes in the estate's containment tree.
    ///   NodeStore's create-on-demand resolution (§7) ensures the wing and
    ///   room nodes exist before the drawer is filed.
    /// - Not idempotent on its own. A default-roster wing's charter id is fixed,
    ///   so a second write for that wing names the same drawer id, and no existence
    ///   check runs here. GeniusLocusKit's `seedDefaultWings` checks for existing
    ///   charters first and is the entry point to use.
    ///
    /// - Parameters:
    ///   - wingName: the wing to seed. Must not be empty.
    ///   - hintText: plain-language role description to file as the hint memory.
    ///   - addedBy: audit actor identifier (honest provenance only).
    ///   - embeddingModelID: the estate's normal embedding model id.
    ///   - now: deterministic write timestamp threaded from the provision call.
    /// - Throws: `LocusKitError.invalidContent` if `wingName` is empty;
    ///   substrate errors from the underlying write.
    func seedWing(
        _ wingName: String,
        hint hintText: String,
        addedBy: String,
        embeddingModelID: String,
        now: Date
    ) async throws {
        guard !wingName.isEmpty else {
            throw LocusKitError.invalidContent("seedWing: wingName must not be empty")
        }
        // resolve wing/room to node IDs via NodeStore's
        // create-on-demand resolution, same as the capture verb. The
        // root must already exist (the provision caller seeds it).
        guard let root = try await nodeStore.rootNode() else {
            throw LocusKitError.databaseUnavailable(
                "seedWing: estate root node not found — estate not provisioned")
        }
        let wingNode = try await nodeStore.createNode(
            displayName: wingName, parentId: root.id, now: now)
        let roomNode = try await nodeStore.createNode(
            displayName: hintRoom, parentId: wingNode.id, now: now)

        // Canonical charter identity: roster wings get a FIXED drawer id and
        // the FIXED charterSeedDate filing instant (see DefaultWings.swift for
        // the recency-exclusion and determinism rationale). Node creation above
        // keeps the caller's `now` — only the drawer row is pinned. A wing not
        // in the default roster falls back to the ordinary random id + `now`.
        let rosterIndex = defaultWings.firstIndex(where: { $0.name == wingName })
        let charterID = rosterIndex.map { charterDrawerID(forWingIndex: $0) } ?? UUID().uuidString
        let charterStamp = rosterIndex != nil ? charterSeedDate : now

        // UDC "001" (Knowledge) is the canonical code for self-describing /
        // meta-knowledge drawers per spec I-5 (udcCode must not be empty).
        // The hint uses the caller-supplied embedding model ID so it is
        // indexed semantically and recallable like any other drawer.
        let drawer = Drawer(
            id: charterID,
            content: hintText,
            parentNodeId: roomNode.id.uuidString,
            addedBy: addedBy,
            filedAt: charterStamp,
            embeddingModelID: embeddingModelID,
            udcCode: hintUDCCode,
            // Structural seeds emit their own subject (SPEC § 14): a hint
            // drawer exists in EVERY estate, so a NULL subject here would be
            // permanent, unpayable debt in every debt count. Deterministic —
            // the wing name states exactly what the hint asserts. Distinct
            // pipeline tag so a regeneration sweep can target seeds.
            subject: String("Charter hint: how to use the \(wingName) wing.".prefix(DrawerStore.subjectLengthContract)),
            subjectPipelineVersion: "seed-v1",
            subjectAt: charterStamp
        )
        // Route through the covered chokepoint so the container fingerprint
        // is maintained — same structural guarantee as ordinary capture.
        try await addDrawerCovered(drawer, now: now)
    }
}
