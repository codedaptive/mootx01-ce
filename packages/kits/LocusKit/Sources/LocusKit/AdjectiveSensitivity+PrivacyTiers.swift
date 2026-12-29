import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Privacy-tier predicates

public extension AdjectiveSensitivity {

    /// Decode a raw bits 6-11 value UP to the nearest declared tier at or
    /// above it: 0 is normal, 1-16 elevated, 17-32 restricted, 33 and above
    /// secret. Decodes that feed a write or an access decision must use this
    /// one, never `init(rawValue:) ?? .normal`: an off-tier value is a row
    /// whose tier is not known, and reading it as normal would let it through
    /// every ceiling (LOCUSKIT_SPEC § 5 B-8c). Used by the tunnel stamp
    /// (`DrawerStore.stampedTunnel`), the tombstone unlock check on the target
    /// and its siblings, and `Drawer.adjectiveSensitivityReadUp`. The downward
    /// decode, `Drawer.adjectiveSensitivity`, also fails closed: an undeclared
    /// raw there is `.secret`, which is never less strict than this result.
    /// The two agree on every declared tier.
    static func upward(raw: Int64) -> AdjectiveSensitivity {
        switch raw {
        case ...0: return .normal
        case 1...16: return .elevated
        case 17...32: return .restricted
        default: return .secret
        }
    }

    /// `true` for sensitivity values that belong to the **Normal tier**
    /// per data-movement privacy tiers: `.normal` (raw 0) and `.elevated` (raw 16).
    ///
    /// Normal-tier drawers are eligible for free bulk export. This predicate
    /// is the enforcement hook that VaultKit's export path consults to
    /// determine whether a drawer may ride a bulk channel without additional
    /// friction.
    ///
    /// Tier mapping per data-movement privacy tiers (four sensitivity values to three tiers):
    ///   `.normal`     → Normal tier  → `isBulkExportable = true`
    ///   `.elevated`   → Normal tier  → `isBulkExportable = true`
    ///   `.restricted` → Private tier → `isBulkExportable = false`
    ///   `.secret`     → Secret tier  → `isBulkExportable = false`
    var isBulkExportable: Bool {
        switch self {
        case .normal, .elevated: return true
        case .restricted, .secret: return false
        }
    }

    /// `true` for sensitivity values that belong to the **Private tier**
    /// per data-movement privacy tiers: `.restricted` (raw 32).
    ///
    /// Private-tier drawers require an owner-held key at execution time before
    /// participating in bulk operations. By default they are excluded from bulk
    /// export; an explicit scope option in VaultKit may include them when the
    /// key ceremony is satisfied.
    ///
    /// Tier mapping per data-movement privacy tiers:
    ///   `.normal`     → Normal tier  → `requiresOwnerKeyForBulk = false`
    ///   `.elevated`   → Normal tier  → `requiresOwnerKeyForBulk = false`
    ///   `.restricted` → Private tier → `requiresOwnerKeyForBulk = true`
    ///   `.secret`     → Secret tier  → `requiresOwnerKeyForBulk = false`
    var requiresOwnerKeyForBulk: Bool {
        switch self {
        case .restricted: return true
        case .normal, .elevated, .secret: return false
        }
    }

    /// `true` for sensitivity values that belong to the **Secret tier**
    /// per data-movement privacy tiers: `.secret` (raw 48).
    ///
    /// Secret-tier drawers never ride bulk channels under any scope option.
    /// This predicate is the hard exclusion gate: VaultKit's export path
    /// must reject secret-tier drawers regardless of any other scope
    /// configuration.
    ///
    /// Tier mapping per data-movement privacy tiers:
    ///   `.normal`     → Normal tier  → `isExcludedFromBulk = false`
    ///   `.elevated`   → Normal tier  → `isExcludedFromBulk = false`
    ///   `.restricted` → Private tier → `isExcludedFromBulk = false`
    ///   `.secret`     → Secret tier  → `isExcludedFromBulk = true`
    var isExcludedFromBulk: Bool {
        switch self {
        case .secret: return true
        case .normal, .elevated, .restricted: return false
        }
    }
}
