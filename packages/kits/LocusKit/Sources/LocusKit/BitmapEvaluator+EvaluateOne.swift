import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension BitmapEvaluator {
    /// Compile a single Filter case to a bitmap-tier predicate. Cases
    /// outside the bitmap tier (structured / content)
    /// pass at this stage; they are evaluated in their respective tiers.
    static func evaluateOne(
        _ filter: Filter, adj: Int64, op: Int64, prov: Int64
    ) -> Bool {
        switch filter {

        // State axis (adjective bits 0–5). Each cluster is its declared raws
        // (`DeclaredStateRaws`); an undeclared raw matches no cluster filter.
        case .currentlyBelieve:
            return stateRawIn(adj, DeclaredStateRaws.currentlyBelieved)
        case .usedToBelieve:
            return stateRawIn(adj, DeclaredStateRaws.knewPast)
        case .knewOnceAndErased:
            return stateRawIn(adj, DeclaredStateRaws.terminal)
        case .state(let s):
            return andMask(adj, mask: adjStateMask, expected: Int64(s.rawValue))
        case .stateInCluster(let c):
            switch c {
            case .knowNow:  return stateRawIn(adj, DeclaredStateRaws.currentlyBelieved)
            case .knewPast: return stateRawIn(adj, DeclaredStateRaws.knewPast)
            case .terminal: return stateRawIn(adj, DeclaredStateRaws.terminal)
            }

        // Trust axis (adjective bits 18–23 per cookbook §2.3)
        case .trustworthy:
            return thresholdCompare(adj, mask: adjTrustMask, shift: adjTrustShift,
                                    op: .lessThan, value: trustThreshold)
        case .requiresConfirmation:
            return thresholdCompare(adj, mask: adjTrustMask, shift: adjTrustShift,
                                    op: .greaterThanOrEqual, value: trustThreshold)
        case .trust(let t):
            return andMask(adj, mask: adjTrustMask,
                           expected: Int64(t.rawValue) << adjTrustShift)
        case .trustAtMost(let t):
            return thresholdCompare(adj, mask: adjTrustMask, shift: adjTrustShift,
                                    op: .lessThanOrEqual, value: Int64(t.rawValue))

        // Adjective sensitivity axis (adjective bits 6–11).
        // Distinct from the provenance sensitivity axis (bits 30–35 of
        // `provenance`); Filter cases route to the adjective axis per
        // spec § 7.9.2 because that is the access-gate-relevant tier.
        case .sensitivity(let s):
            return andMask(adj, mask: adjSensMask,
                           expected: Int64(s.rawValue) << adjSensShift)
        case .sensitivityAtMost(let s):
            return sensitivityAtMost(adj, ceiling: s)

        // Exportability axis (adjective bits 12–17)
        case .exportable:
            return andMask(adj, mask: adjExportMask,
                           expected: Int64(AdjectiveExportability.public_.rawValue) << adjExportShift)
        case .contained:
            return andMask(adj, mask: adjExportMask,
                           expected: Int64(AdjectiveExportability.private_.rawValue) << adjExportShift)

        // Provenance — confirmation axis (bits 18–23)
        case .userConfirmed:
            return thresholdCompare(prov, mask: provConfirmMask, shift: provConfirmShift,
                                    op: .greaterThanOrEqual, value: provUserConfirmed)
        case .automatedConfirmedOnly:
            return andMask(prov, mask: provConfirmMask,
                           expected: Int64(Confirmation.automatedConfirmed.rawValue) << provConfirmShift)
        case .unconfirmed:
            return andMask(prov, mask: provConfirmMask, expected: 0)

        // Provenance — other axes
        case .sourceType(let s):
            return andMask(prov, mask: provSourceMask,
                           expected: Int64(s.rawValue) << provSourceShift)
        case .confidenceAtLeast(let c):
            return thresholdCompare(prov, mask: provConfidenceMask, shift: provConfidenceShift,
                                    op: .greaterThanOrEqual, value: Int64(c.rawValue))
        case .channel(let ch):
            return andMask(prov, mask: provChannelMask,
                           expected: Int64(ch.rawValue) << provChannelShift)

        // Operational axes
        case .captureChannel(let c):
            return andMask(op, mask: opChannelMask,
                           expected: Int64(c.rawValue) << opChannelShift)
        case .contentKind(let k):
            return andMask(op, mask: opContentKindMask,
                           expected: Int64(k.rawValue) << opContentKindShift)
        case .hasFeatureFlag(let f):
            // Feature flags are an OptionSet whose rawValue is already
            // bit-positioned; a non-zero intersection means at least one
            // requested flag is set.
            return (op & f.rawValue) != 0

        // Recall tier gate (SPEC_CONSOLIDATION_VAGUE_RECALL §4.2,
        // cookbook §2.4.2). Evaluates against the operational bitmap bits
        // 20–21: is_vague (bit 20) and represented_by_vague (bit 21).
        case .recallTier(let tier):
            switch tier {
            case .currentAndVague:
                // Default: include ordinary drawers (bit 21 = 0) and vague items
                // (bit 20 = 1, bit 21 = 0). Exclude absorbed constituents (bit 21 = 1).
                // Predicate: (operationalBitmap & 0x200000) == 0
                return (op & DrawerFeatureFlags.representedByVague.rawValue) == 0
            case .all:
                // No bitmap gate — include everything.
                return true
            case .vagueOnly:
                // Only vague items: bit 20 must be set.
                return (op & DrawerFeatureFlags.isVague.rawValue) != 0
            case .currentOnly:
                // Only ordinary episodic drawers: neither bit 20 nor bit 21 set.
                return (op & (DrawerFeatureFlags.isVague.rawValue
                              | DrawerFeatureFlags.representedByVague.rawValue)) == 0
            }

        // Composition — bitmap-tier portion (structured / content cases
        // inside the children pass at this tier and are re-evaluated
        // in the structured / content stages where they belong).
        case .all(let fs):
            return fs.allSatisfy { evaluateOne($0, adj: adj, op: op, prov: prov) }
        case .any(let fs):
            return fs.contains { evaluateOne($0, adj: adj, op: op, prov: prov) }
        case .not(let f):
            return !evaluateOne(f, adj: adj, op: op, prov: prov)

        // Non-bitmap cases — pass at this tier, evaluated in their own
        // tier (BitmapEvaluator+StructuredTier.swift, +ContentTier.swift). Includes structured (room/wing/time/lattice) and
        // content (.contentMatches).
        default:
            return true
        }
    }
}
