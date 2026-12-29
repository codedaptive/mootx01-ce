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
    // MARK: - propose

    /// Create a proposal targeting a row in the estate.
    ///
    /// Validates that the target drawer exists, assembles the `operationalBitmap`
    /// from `ProposeFrame.kind` (bits 0–5), a `.drawer` target object type
    /// (bits 6–11), and the three operational axes `frame.confirmation`
    /// (bits 12–17), `frame.generatedBy` (bits 18–23), and `frame.confidence`
    /// (bits 24–29), sets `adjectiveBitmap` state to `.pending`, derives
    /// `candidateState` and `latticeAnchor` from the target drawer, then calls
    /// `DrawerStore.addProposal`. Per cookbook §§2.4, 10.7.
    ///
    /// - Parameters:
    ///   - frame: propose slots. `frame.target` must be non-empty and identify an
    ///     existing drawer; throws `LocusKitError.drawerNotFound` otherwise.
    ///   - now: deterministic write timestamp (passed from the outermost public
    ///     boundary per CLAUDE.md deterministic-clock rule).
    /// - Returns: the stored `Proposal` with its generated id and bitmaps set.
    /// - Throws: `LocusKitError.drawerNotFound` if `frame.target` does not exist.
    func propose(_ frame: ProposeFrame, now: Date) async throws -> Proposal {
        guard !frame.target.isEmpty else {
            throw LocusKitError.invalidContent("propose target must not be empty")
        }
        guard let targetDrawer = try await store.getDrawer(id: frame.target) else {
            throw LocusKitError.drawerNotFound(id: frame.target)
        }

        // Operational bitmap, five typed axes per cookbook §2.4, each packed into
        // its own 6-bit window via the conformance-gated BitField.writeField:
        //   bits 0–5   ProposalKind             = frame.kind
        //   bits 6–11  ProposalTargetObjectType = .drawer (propose targets a drawer)
        //   bits 12–17 ProposalConfirmationSource = frame.confirmation
        //   bits 18–23 ProposalGeneratedByClass   = frame.generatedBy
        //   bits 24–29 ProposalConfidenceBucket   = frame.confidence
        // The three operational axes default (.human / .dreamingDaemon / .null),
        // which are their raw-0 values, so a frame that leaves them unset writes
        // zero fields. The read accessors in
        // ProposalOperational.swift (confirmationSource / generatedByClass /
        // confidenceBucket) decode these exact positions.
        var opBitmap = BitField.writeField(Int64(frame.kind.rawValue), into: 0, shift: 0, width: 6)
        opBitmap = BitField.writeField(Int64(ProposalTargetObjectType.drawer.rawValue), into: opBitmap, shift: 6, width: 6)
        opBitmap = BitField.writeField(Int64(frame.confirmation.rawValue), into: opBitmap, shift: 12, width: 6)
        opBitmap = BitField.writeField(Int64(frame.generatedBy.rawValue), into: opBitmap, shift: 18, width: 6)
        opBitmap = BitField.writeField(Int64(frame.confidence.rawValue), into: opBitmap, shift: 24, width: 6)

        // Adjective bitmap: set state to .pending (bits 0–5, raw value 1) and
        // inherit the target drawer's sensitivity in bits 6–11 (§D.2). Proposals
        // derive from the target so they carry its tier at birth — surfaces that
        // read proposals later get the sensitivity gate for free. The propose
        // frame names one target, so the target is the only endpoint stamped.
        var adjBitmap = BitField.writeField(
            Int64(State.pending.rawValue),
            into: 0,
            shift: 0,
            width: 6
        )
        adjBitmap = BitField.writeField(
            Int64(targetDrawer.adjectiveSensitivity.rawValue),
            into: adjBitmap,
            shift: 6,
            width: 6
        )

        // candidateState derives from the target drawer's current adjectiveBitmap —
        // the accept path will apply this to the target if confirmed.
        let candidateState = targetDrawer.adjectiveBitmap

        // latticeAnchor is assembled from the target drawer's four anchor fields.
        // Drawer stores the fields individually; LatticeAnchor is the composite type.
        let latticeAnchor = LatticeAnchor(
            udcCode: targetDrawer.udcCode,
            udcFacets: targetDrawer.udcFacets,
            wikidataQID: targetDrawer.wikidataQID,
            wikidataQidsSecondary: targetDrawer.wikidataQidsSecondary
        )

        let proposal = Proposal(
            targetRowID: frame.target,
            justification: frame.justification,
            candidateState: candidateState,
            latticeAnchor: latticeAnchor,
            adjectiveBitmap: adjBitmap,
            operationalBitmap: opBitmap,
            filedAt: now
        )
        try await store.addProposal(proposal)
        return proposal
    }
}
