import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// @guardian-pair: trust-basis Trust.allCases <-> AuditGate.basis[trust].legalValues (raw set equality)
// @guardian-pair: s1-trust-threshold trust < 3 <-> Trust.canonical (rawValue ==)
/// Trust axis — how the substrate qualifies the row's reliability.
/// Lives in bits 18–23 of `Drawer.adjectiveBitmap` (6 bits, 64
/// values; 7 used at raws 0–6, 57 reserved). Per cookbook §2.3.
///
/// `ambient = 6` is the ambient-sample case (cookbook §2.3, with the noun
/// type in §2.5). `Comparable` compares raw values, so `ambient` orders
/// above `proposed`.
///
/// `Comparable` so retrieval-layer filters such as
/// `drawer.trust >= .canonical` compose without raw-value math, the
/// same pattern `Confidence` uses in `Confidence.swift`.
///
/// Because `Comparable` orders by raw value, `.ambient` (6) compares
/// above `.canonical` (3), and an undeclared raw decodes to `.ambient` as its
/// fail-closed fallback (see `Drawer.trust`). A comparison floor such as
/// `trust >= .canonical` therefore admits `.ambient` and every undeclared raw.
/// The `accept` floor names the admitted raws instead: `.canonical`,
/// `.derived` and `.proposed` (the S-1 pre-check in `Estate.mutate`, `Estate+mutate.swift`).
public enum Trust: Int, Sendable, Codable, Comparable {
    case verbatim = 0
    case observed = 1
    case imported = 2
    case canonical = 3
    case derived = 4
    case proposed = 5
    case ambient = 6     // cookbook §2.3

    public static func < (lhs: Trust, rhs: Trust) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
