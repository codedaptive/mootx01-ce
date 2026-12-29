// KGFact's stored properties and designated init alone pass 150 lines; the type stays whole under the small-files conversion's no-logic-change rule.
import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// A knowledge-graph fact extracted from drawer content per spec
/// `docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md` § 4.1.
///
/// `KGFact` is the first-class noun for rung 1.5 of the substrate: a
/// subject-predicate-object triple distilled from a verbatim drawer,
/// retaining a backreference to the source drawer so the fact's
/// provenance is always recoverable.
///
/// The `kg_facts` table and CRUD path are implemented in `DrawerStore`
/// (`addKGFact`, `getKGFact`, `getKGFacts`, `allKGFacts`).
///
/// Three Int64 bitmap columns carry the operational axes, and a fourth,
/// `templateBitmap`, records the templates that produced the fact:
///
/// - `adjectiveBitmap` — state, trust, sensitivity, exportability per
///   § 5.5. Accessors are in `KGFact+AdjectiveAccessors.swift`, as `Drawer`'s are in `Drawer+AdjectiveAccessors.swift`;
///   `KGFact` reuses the same encoding so a fact and its source
///   drawer can be filtered by the same retrieval-layer predicates.
/// - `operationalBitmap` — extractor class, assertion kind,
///   specificity, confidence band, the canonical flag per § 5.6, and
///   the provisional flag (bit 15, contract 2.0.0 C17).
///   The four enums are in `KGExtractorClass.swift`, `KGAssertionKind.swift`,
///   `KGSpecificity.swift` and `KGConfidenceBand.swift`; see
///   `KGFact+ExtractionAxes.swift` for the
///   computed accessors (`extractorClass`, `assertionKind`,
///   `specificity`, `confidenceBand`, `isCanonical`, `isProvisional`).
/// - `provenanceBitmap` — source type, confirmation, confidence,
///   channel, sensitivity per `the packed provenance layout`.
///   Carried verbatim from the source drawer's provenance at
///   extraction time. Provenance accessors shared with `Drawer`
///   live in `Drawer+ProvenanceAccessors.swift`.
///
/// - `templateBitmap` — one permanent bit per template, bits 0–62
///   (ADR-037). The template-to-bit table lives in the template library,
///   not here.
///
/// All four bitmaps default to `0` so callers extracting facts without
/// operational metadata get the safe baseline (extractor `.manual`,
/// assertion `.asserted`, specificity `.general`, confidence `.unknown`,
/// non-canonical, not provisional) without having to thread every axis
/// through the call site.
///
/// GeniusLocusKit's derivation receiver decodes this type from another
/// device's bytes: a field added here is classified in its received JSON
/// positions (dictionary, identifier, integer, text or number; see
/// `ReceivedJSON`).
public struct KGFact: Equatable, Hashable, Codable, Sendable {

    /// Stable identifier for this fact. Defaults to a fresh UUID
    /// string when omitted; callers replaying or importing already-
    /// extracted facts supply a deterministic id (typically derived
    /// from `sourceDrawerID` + `subject` + `predicate` + `object`) so
    /// the kg_facts table can dedupe on re-extraction.
    public let id: String

    /// Subject of the triple. Free-form string; the substrate does
    /// not enforce an entity vocabulary at this layer. Entity
    /// canonicalisation is a downstream concern, not done at this layer.
    public let subject: String

    /// Predicate of the triple — the relationship vocabulary item
    /// linking subject and object. Free-form string at this rung;
    /// closed vocabularies (e.g., the tunnel-kind enum's relationship
    /// names) are enforced only by the agents extracting facts, not
    /// by the value type.
    public let predicate: String

    /// Object of the triple. Free-form string. May reference another
    /// entity by id or carry a literal value depending on the
    /// predicate; the value type makes no distinction.
    public let object: String

    /// Identifier of the drawer this fact was extracted from — a
    /// **local** drawer id, or `""` when the fact is not anchored to a
    /// drawer. Nothing else is ever stored here: a host identity, a
    /// foreign palace's key, and a foreign record id each have their own
    /// field below. A non-empty value must resolve to a drawer in this
    /// estate; the capture verb fails the write when it does not.
    /// Cross-drawer derivations (multi-source synthesis) record the
    /// primary source here. LocusKit stores no secondary-source link for a
    /// fact: `fact_derivation_bindings` binds a fact to its derivation result
    /// and digests, not to its sources.
    public let sourceDrawerID: String

    /// Identity of the agent or host binary that filed this fact — for
    /// example `"mootx01"` or `"aria-mcp-server"` when the fact arrives
    /// through the MCP surface. Free-form; `""` when the filer is not
    /// recorded. This is provenance about *who wrote the row*, which is
    /// a different question from which drawer the fact was drawn from,
    /// so it does not share `sourceDrawerID`'s slot.
    public let addedBy: String

    /// The foreign palace's stable source key for the drawer this fact
    /// anchors to, carried verbatim from the exporting estate. Set only
    /// on palace-imported facts; `""` otherwise. The key is meaningful
    /// in the *foreign* estate's namespace and resolves to no local
    /// drawer, which is why it cannot live in `sourceDrawerID`.
    ///
    /// The palace re-import dedup signature is built over this value, so it
    /// must survive round-trips byte-for-byte.
    public let foreignSourceKey: String

    /// The foreign palace's own identifier for the record that produced
    /// this fact — the triple id, e.g. `"t_fleet_works_with_skippy_0001"`.
    /// Set only on palace-imported facts; `""` otherwise. Like
    /// `foreignSourceKey` this names a row in the foreign estate, not a
    /// local drawer.
    public let foreignRecordID: String

    /// Verbatim evidence from the source drawer. Empty for manual, imported,
    /// or legacy facts that predate source-grounded extraction.
    public let evidenceQuote: String

    /// Half-open evidence range in Unicode code points. `-1/-1` means the
    /// fact has no machine-resolved source range.
    public let evidenceStart: Int
    public let evidenceEnd: Int

    /// UTF-8 byte form of the same half-open evidence range. Kept alongside
    /// code-point offsets so no reader has to infer which index unit the
    /// other uses.
    public let evidenceStartUTF8Byte: Int
    public let evidenceEndUTF8Byte: Int

    /// SHA-256 of the exact source content used for extraction.
    public let sourceDigest: String

    /// Provider/model/schema provenance for rebuild and audit.
    public let extractorProviderID: String
    public let extractorModelID: String
    public let extractorModelVersion: String
    public let extractionSchemaVersion: String

    /// Rebuildable lexical/vector input for fact-first recall. This is a
    /// retrieval projection, never an assertion shown to a caller.
    public let searchProjection: String
    public let searchProjectionVersion: String

    /// Adjective bitmap encoding state, trust, sensitivity, and
    /// exportability per spec § 5.5. Shares the encoding with
    /// `Drawer.adjectiveBitmap`; the accessors are in the adjective
    /// extension in `KGFact+AdjectiveAccessors.swift`, mirroring `Drawer+AdjectiveAccessors.swift`. Defaults to `0`
    /// (state `.active`, trust `.verbatim`, sensitivity `.normal`,
    /// exportability `.private_`).
    public let adjectiveBitmap: Int64

    /// Operational bitmap encoding extractor class, assertion kind,
    /// specificity, confidence band, the canonical flag per spec
    /// § 5.6, and the provisional flag (bit 15). See
    /// `KGExtractorClass.swift`, `KGAssertionKind.swift`, `KGSpecificity.swift`
    /// and `KGConfidenceBand.swift` for the four enums and
    /// `KGFact+ExtractionAxes.swift` for the computed
    /// accessors. Defaults to `0` (extractor `.manual`, assertion
    /// `.asserted`, specificity `.general`, confidence `.unknown`,
    /// `isCanonical` and `isProvisional` false).
    public let operationalBitmap: Int64

    /// Provenance bitmap carried from the source drawer at extraction
    /// time per `the packed provenance layout`. Held verbatim so a
    /// fact's source-type / confirmation / confidence / channel /
    /// sensitivity remain recoverable without joining back to the
    /// drawer row. Defaults to `0` (all axes unknown / sensitivity
    /// normal).
    public let provenanceBitmap: Int64

    /// Templates that produced this fact (ADR-037, `kg_facts.template_bitmap`):
    /// bit n set means the template whose library definition carries
    /// `bit: n` produced it. A mask rather than an ID so one fact can record
    /// several templates. `0` records no template: manual, imported, legacy
    /// and non-template extractor facts. Bit 63 is never assigned. LocusKit
    /// stores and filters the mask; the template library owns the names.
    public let templateBitmap: Int64

    /// When this fact was filed. Stored as TEXT ISO8601 in SQLite
    /// per the MOOTx01 fleet rule.
    public let filedAt: Date

    /// Designated initializer.
    public init(
        id: String = UUID().uuidString,
        subject: String,
        predicate: String,
        object: String,
        sourceDrawerID: String,
        addedBy: String = "",
        foreignSourceKey: String = "",
        foreignRecordID: String = "",
        evidenceQuote: String = "",
        evidenceStart: Int = -1,
        evidenceEnd: Int = -1,
        evidenceStartUTF8Byte: Int = -1,
        evidenceEndUTF8Byte: Int = -1,
        sourceDigest: String = "",
        extractorProviderID: String = "",
        extractorModelID: String = "",
        extractorModelVersion: String = "",
        extractionSchemaVersion: String = "",
        searchProjection: String = "",
        searchProjectionVersion: String = "",
        adjectiveBitmap: Int64 = 0,
        operationalBitmap: Int64 = 0,
        provenanceBitmap: Int64 = 0,
        templateBitmap: Int64 = 0,
        filedAt: Date
    ) {
        self.id = id
        self.subject = subject
        self.predicate = predicate
        self.object = object
        self.sourceDrawerID = sourceDrawerID
        self.addedBy = addedBy
        self.foreignSourceKey = foreignSourceKey
        self.foreignRecordID = foreignRecordID
        self.evidenceQuote = evidenceQuote
        self.evidenceStart = evidenceStart
        self.evidenceEnd = evidenceEnd
        self.evidenceStartUTF8Byte = evidenceStartUTF8Byte
        self.evidenceEndUTF8Byte = evidenceEndUTF8Byte
        self.sourceDigest = sourceDigest
        self.extractorProviderID = extractorProviderID
        self.extractorModelID = extractorModelID
        self.extractorModelVersion = extractorModelVersion
        self.extractionSchemaVersion = extractionSchemaVersion
        self.searchProjection = searchProjection
        self.searchProjectionVersion = searchProjectionVersion
        self.adjectiveBitmap = adjectiveBitmap
        self.operationalBitmap = operationalBitmap
        self.provenanceBitmap = provenanceBitmap
        self.templateBitmap = templateBitmap
        self.filedAt = filedAt
    }
}
