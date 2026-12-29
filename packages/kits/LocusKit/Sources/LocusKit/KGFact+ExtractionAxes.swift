import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

public extension KGFact {

    /// Decode bits 0–3 of `operationalBitmap` as a `KGExtractorClass`.
    /// Unrecognised raw values (6–15 are reserved) decode as `.manual`, the
    /// case documented as human-asserted. `.manual` is the safe baseline: an
    /// unknown extractor must not read as a more trusted class.
    var extractorClass: KGExtractorClass {
        // extractor_class at bits 0-3.
        KGExtractorClass(rawValue: Int(BitField.extractField(operationalBitmap, shift: 0, width: 4))) ?? .manual
    }

    /// Decode bits 4–6 of `operationalBitmap` as a `KGAssertionKind`.
    /// Returns `.asserted` for unrecognised raw values (raws 4–7 are
    /// reserved).
    var assertionKind: KGAssertionKind {
        // assertion_kind at bits 4-6.
        KGAssertionKind(rawValue: Int(BitField.extractField(operationalBitmap, shift: 4, width: 3))) ?? .asserted
    }

    /// Decode bits 7–9 of `operationalBitmap` as a `KGSpecificity`.
    /// Returns `.general` for unrecognised raw values, including the
    /// intentionally-gapped scale raws 1, 3, 5 (sentinels) and the
    /// unused raw 7.
    var specificity: KGSpecificity {
        // specificity at bits 7-9.
        KGSpecificity(rawValue: Int(BitField.extractField(operationalBitmap, shift: 7, width: 3))) ?? .general
    }

    /// Decode bits 10–12 of `operationalBitmap` as a
    /// `KGConfidenceBand`. Returns `.unknown` for unrecognised raw
    /// values, including the intentionally-gapped scale raws 3, 5
    /// (sentinels) and the unused raw 7.
    var confidenceBand: KGConfidenceBand {
        // confidence_band at bits 10-12.
        KGConfidenceBand(rawValue: Int(BitField.extractField(operationalBitmap, shift: 10, width: 3))) ?? .unknown
    }

    /// Decode bit 13 of `operationalBitmap`. True when this fact has
    /// been promoted to canonical-to-estate status (a fact every
    /// agent in the estate should treat as load-bearing); false when
    /// it is local to its source drawer.
    var isCanonical: Bool {
        // bit 13 (1 = canonical_to_estate).
        BitField.extractFlag(operationalBitmap, bit: 13)
    }

    /// Decode bit 15 of `operationalBitmap` (contract 2.0.0 C17). True for
    /// a machine-extracted fact the user has not yet accepted or declined:
    /// every fact the extraction duty stores is provisional. A manually
    /// filed fact is not, and neither is any fact stored before the bit
    /// existed (they predate review), which is why provisional is the set
    /// bit and accepted the clear one. Accept clears the bit
    /// (`DrawerStore.acceptKGFact`); decline retires the fact.
    var isProvisional: Bool {
        BitField.extractFlag(operationalBitmap, bit: Self.provisionalBit)
    }

    /// The bit position of `isProvisional` in `operationalBitmap`.
    static let provisionalBit = 15
    /// `isProvisional` as a mask over `operationalBitmap`.
    static let provisionalMask: Int64 = 1 << 15
    /// The fact review bits of `operationalBitmap`: today bit 15
    /// (`isProvisional`) alone. The accept audit entry records only these
    /// bits, so a derived signal such as bit 14 (`factVectorsIndexed`) or an
    /// extraction axis never enters a review record.
    static let reviewBitsMask: Int64 = provisionalMask
    /// Bit 16 — the cloud Jev judge decided this fact: its confidence is
    /// Jev's p(true), which passed its template group's cut. Clear means the
    /// on-device judge decided it, or no judge did; every fact stored before
    /// the bit existed reads clear, which is correct, since Jev never judged
    /// one. Written by the fact duty (`GeniusLocusKit.factOperationalBitmap`)
    /// and rewritten by an identity refresh with the other extraction axes.
    /// Inside the write-gate vocabulary's `feature_flags` bitset slot
    /// (operational bits 12–23), so gated writes admit it. Travels with the
    /// fact on sync.
    ///
    /// Wire value: 1 << 16 = 65536 (0x10000). Never reuse this position.
    static let judgedByJevBit = 16
    /// `isJudgedByJev` as a mask over `operationalBitmap`.
    static let judgedByJevMask: Int64 = 1 << 16

    /// Decode bit 16 of `operationalBitmap`: true when the Jev judge decided
    /// the fact.
    var isJudgedByJev: Bool {
        operationalBitmap & KGFact.judgedByJevMask != 0
    }

    /// The extraction axes of `operationalBitmap`: bits 0-12 (extractor
    /// class, assertion kind, specificity and confidence band) and bit 16
    /// (which judge decided it), the bits the fact duty writes for each pass.
    /// An identity refresh (LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh)
    /// rewrites exactly these; bit 13 (canonical), bit 14 (span vectors, which
    /// encode subject, predicate and object, none of which a refresh changes),
    /// bit 15 (review state) and bits 17-62 keep their stored values.
    static let extractionAxesMask: Int64 = ((1 << 13) - 1) | judgedByJevMask
}
