// GeniusLocusKit+declineMatrixSuppresses.swift
//
// The contradiction lanes' write step.
//
// REVIEW LADDER: Rejected / Proposed / Endorsed / Accepted.
// Every proposal files as a lifecycle-`.proposed` `contradicts` tunnel.
// A model (AI) reviewer may REJECT (withdraw, via `objectToTunnel`) and
// ENDORSE (bit 14 via `endorseTunnel` — NOT a lifecycle case; the
// tunnel stays proposed). ONLY the user ACCEPTS: edge activation is
// human-authoritative through `respondToTunnel(accept: true)`, and no
// GLK path promotes endorsements to `.active`. Reviewer identity is
// recorded in the tunnel's ext ledger on every transition
// (LocusKit `TunnelReviewLedger`).
//
// TIER-LABELED FILING: all three tiers file proposals, each under its own
// label family:
//   tier 1 (typed proof)        — "dcp: <ruleID>@<ruleVersion> …"
//   tier 2 (structural lexical) — "tier2:<cueKind>@<cueVersion> …"
//   tier 3 (value divergence)   — "tier3:<cueKind>@<cueVersion> …"
// Tier-2/3 proposals classify out of the SAME lexical retrieval pass
// the tiered search reads (`lexicalTierScan`) — borderline candidates
// become reviewable proposals.
// `conflictCueVersion` is the F15 mirror for the lexical families: a
// cue-engine evolution bumps it, renewing rejections.
//
// COEXISTING LABEL FAMILY: the lexical hunter's `hunter: …` filing in
// `huntContradictions` stays outside the decline matrix (its own dedup
// lives in the hunter). Live `hunter:` tunnels suppress ALL new filings
// via the live-pair rule; withdrawn `hunter:` tunnels suppress nothing
// here — a rejected textual guess is not a rejection of a typed proof,
// the special case of the tier ordering below.
//
// Sensitivity ceiling: a proven finding whose endpoint sensitivity
// ceiling exceeds Elevated is never proposed — the same policy, the same
// raw-value comparison, and the same position ahead of the dedup check
// that the lexical hunter applies before it screens a pair
// (GeniusLocusKit+huntContradictions.swift). Ceiling skips are counted apart from dedup
// suppressions so the gate's activity is visible in the report. The
// lexical lanes enforce the same ceiling per-endpoint inside
// `lexicalTierScan` before any candidate is classified.
//
// DECLINE MATRIX (F14/F15, generalized to the tier ordering):
// - ANY live (active or proposed) `contradicts` tunnel between the
//   pair suppresses a new proposal at every tier — the claim is
//   already on the books.
// - A WITHDRAWN or SUPERSEDED tunnel at tier T suppresses:
//     * same-tier re-proposal when the label equals the renewal identity
//       (rule@version / cueKind@cueVersion) or starts with that identity
//       followed by a space — rejection is durable (F14); a version bump
//       is new evidence and files a NEW instance (F15, mirrored by
//       `conflictCueVersion`);
//     * ALL lower-tier (numerically higher) re-filing of the same
//       PAIR, regardless of label: a user who rejected the proof does
//       not want the maybe. Tier ordering is tier1 > tier2 > tier3.
//   A rejection NEVER suppresses a proposal at a HIGHER tier: typed
//   proof outranks a rejected lexical guess (AI-reject T3 then a typed
//   T1 finding → T1 proposes).
// - A withdrawn record with no matrix tier never suppresses a proposal.
// - Whether the rejection was user- or model-authored does not change
//   the matrix — it changes the RECORD: model rejections carry an
//   objection entry (and reviewedBy) in the ext ledger, so a future
//   surface can reopen AI-rejected pairs. User rejections carry only
//   reviewedBy and are not machine-reopenable.

import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {

    /// Decline-matrix tier of a withdrawn tunnel's label family, or nil
    /// when the label is outside the matrix (`hunter: …` and foreign
    /// labels — see the header's COEXISTING LABEL FAMILY note).
    internal static func rejectionTier(ofLabel label: String) -> Int? {
        if label.hasPrefix(conflictProposalLabelPrefix) { return 1 }
        if label.hasPrefix(tier2ProposalLabelPrefix) { return 2 }
        if label.hasPrefix(tier3ProposalLabelPrefix) { return 3 }
        return nil
    }

    /// The decline matrix's suppression decision for one candidate
    /// filing. Pure — unit-tested directly for every direction of the
    /// tier ordering. `withdrawnRecords` is the pair's withdrawn or superseded
    /// history, with nil tiers ignored for labels outside the matrix families.
    ///
    /// Rules (header: DECLINE MATRIX):
    /// - a rejection at a HIGHER tier class (numerically lower) than
    ///   the filing suppresses regardless of label — the rejected proof
    ///   damns the maybe;
    /// - a rejection at the SAME tier suppresses only when its label equals
    ///   the renewal identity or starts with that identity followed by a space
    ///   (F14; version bumps renew per F15);
    /// - a rejection at a LOWER tier class never suppresses;
    /// - a record with a nil tier never suppresses.
    internal static func declineMatrixSuppresses(
        filingTier: UInt8,
        renewalIdentity: String,
        withdrawnRecords: [(tier: UInt8?, label: String)]
    ) -> Bool {
        for record in withdrawnRecords {
            guard let tier = record.tier else { continue }
            if tier < filingTier { return true }
            if tier == filingTier,
               record.label == renewalIdentity || record.label.hasPrefix(renewalIdentity + " ") {
                return true
            }
        }
        return false
    }
}
