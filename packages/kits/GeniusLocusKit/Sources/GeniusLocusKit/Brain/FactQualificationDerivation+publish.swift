import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension FactQualificationDerivation {
    /// Files the whole-source negative receipt: every catalog shape is
    /// negative over `[0, N)` (outcome `filteredNegative`, no reason).
    static func publishNegative(estateID: String, source: Drawer, qualifier: any FactQualifier,
                                policy: FactQualificationPolicy, result: FactQualificationResult,
                                languageHint: String?, storage: any Storage, now: Date) async throws -> DerivationDisposition {
        guard result.inputIdentity != "", result.coveredSpans.count > 0 else {
            throw DerivationStoreError.invalid("qualification result not ready")
        }
        return try await publish(estateID: estateID, source: source, qualifier: qualifier, policy: policy,
            languageHint: languageHint, storage: storage, now: now,
            shapes: FactShapeCatalog.shapes.map(\.id), scope: nil).disposition
    }

    /// Files the chunk qualification a positive plan's exclusions cite: the
    /// shapes the plan did not route are negative over the chunk's UTF-8 byte
    /// `scope` (outcome `filteredNegative`, reason
    /// `qualification-scope-v1:<start>:<end>`, the work key `scopedWorkKey`).
    /// Returns the disposition and the scoped work-key digest a fact result's
    /// scoped clause names. A fact result may cite it only when it is accepted:
    /// the typed publisher refuses a citation of a receipt not accepted here
    /// (`validateQualificationProof`).
    static func publishExclusions(estateID: String, source: Drawer, qualifier: any FactQualifier,
                                  policy: FactQualificationPolicy, languageHint: String?, storage: any Storage,
                                  now: Date, shapes: [String], scope: SourceByteRange) async throws -> (disposition: DerivationDisposition, digest: String) {
        try await publish(estateID: estateID, source: source, qualifier: qualifier, policy: policy,
            languageHint: languageHint, storage: storage, now: now, shapes: shapes, scope: scope)
    }

    /// One qualification receipt: whole-source when `scope` is nil, else the
    /// chunk receipt for `shapes` over `scope`. Stages, prepares and commits it
    /// inside a serializable transaction that re-reads the source row, so a
    /// source edited, tombstoned or re-kinded since inference files nothing
    /// (`.stale`).
    private static func publish(estateID: String, source: Drawer, qualifier: any FactQualifier,
                                policy: FactQualificationPolicy, languageHint: String?, storage: any Storage,
                                now: Date, shapes: [String], scope: SourceByteRange?) async throws -> (disposition: DerivationDisposition, digest: String) {
        let base = workKey(estateID: estateID, source: source, qualifier: qualifier,
            policy: policy, languageHint: languageHint)
        let end = source.content.utf8.count
        let work: WorkKey
        let coverage: DerivationCoverage
        if let scope {
            work = scopedWorkKey(base, shapes: shapes, scope: scope)
            coverage = try scopedReceiptCoverage(shapes: shapes, scope: scope, sourceUTF8ByteCount: end)
        } else {
            // `DerivationResult` stores its coverage normalized (shapes sorted),
            // so the order given here does not reach the envelope bytes.
            work = base
            coverage = DerivationCoverage(requestedShapeIDs: shapes,
                coveredRangesByShape: Dictionary(uniqueKeysWithValues: shapes.map {
                    ($0, [SourceByteRange(start: 0, end: end)])
                }), complete: true)
        }
        let digest = try work.digest()
        let envelope = try DerivationResult(workKey: work, producerDeviceID: "local",
            packageID: qualifier.packageID, providerRecipeID: qualifier.providerRecipeID,
            qualityProfileID: policy.profileID, outcome: .filteredNegative,
            coverage: coverage, artifactRefs: [], createdAt: EpochMillis.from(now))
        let derivations = DerivationStore(storage: storage)
        try await derivations.stage(envelope)
        let snapshot = DerivationSourceSnapshot(revision: work.sourceRevision, text: source.content,
            eligible: source.isFactExtractionSource)
        let acceptance = DerivationAcceptancePolicy(taskID: taskID,
            semanticRecipeID: semanticRecipeID, catalogID: FactShapeCatalog.catalogID,
            targetPolicyRevision: work.targetPolicyRevision, qualityRanks: [policy.profileID: 1])
        let prepared = try await derivations.prepare(resultID: envelope.resultID,
            source: snapshot, policy: acceptance)
        guard prepared.disposition == .ready, let candidate = prepared.prepared else {
            throw DerivationStoreError.invalid(prepared.reason ?? "qualification result not ready")
        }
        let disposition: DerivationDisposition = try await storage.transaction(isolation: .serializable) { transaction in
            let current = try await transaction.rowStore.query(table: "drawers", where: .and([
                .eq(Column(table: "drawers", name: "id"), .text(source.id)), // id-binding: stored-row key
                .eq(Column(table: "drawers", name: "content"), .text(source.content)),
                .isNull(Column(table: "drawers", name: "tombstonedAt")),
                // Pin the adjective and provenance the public row predicate
                // below reads, as the Rust port does. This refuses a state,
                // access or provenance change after inference.
                .eq(Column(table: "drawers", name: "adjectiveBitmap"), .bitmap(source.adjectiveBitmap)),
                .eq(Column(table: "drawers", name: "provenance"), .bitmap(source.provenance)),
            ]), orderBy: [], limit: 1, offset: nil)
            guard source.isFactExtractionSource, let row = current.first else { return .stale }
            let op: Int64
            switch row["operationalBitmap"] {
            case .bitmap(let value)?: op = value
            case .int(let value)?: op = value
            default: return .invalid
            }
            guard (op >> 6) & 63 == Int64(source.contentKind.rawValue) else { return .stale }
            return try await DerivationStore.commit(candidate, currentSource: snapshot,
                rowStore: transaction.rowStore)
        }
        return (disposition, digest)
    }
}
