import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import SubstrateKernel

enum FactQualificationWorkflow {
    static func route(estateID: String, source: Drawer, chunk: FactSourceChunk,
                      request: FactExtractionRequest, extractor: any FactExtractor,
                      qualifier: (any FactQualifier)?, policy: FactQualificationPolicy?,
                      languageHint: String?, storage: any Storage, now: Date) async throws -> FactQualificationRoute {
        let selfSelecting = (extractor as? any ShapedFactExtractor)?.selectsTemplates == true
        let inputLimit = (extractor as? any ShapedFactExtractor)?.shapeCapabilities()
            .map(\.maximumInputTokens).max() ?? 1024
        let shaped = try shapedRequest(estateID: estateID, source: source, request: request,
            extractor: extractor, languageHint: languageHint)
        var routed = shaped
        var excluded: [String] = []
        var qualificationWorkKey: String?
        if !selfSelecting, let qualifier, let policy {
            let qualifying = ShapedFactRequest(request: shaped.request,
                sourceRevision: shaped.sourceRevision, catalogID: shaped.catalogID,
                shapeIDs: shaped.shapeIDs, languageHint: shaped.languageHint,
                attribution: shaped.attribution, sourceContext: shaped.sourceContext,
                workBudget: .init(maximumInputTokens: inputLimit, maximumChunks: 32,
                    maximumFacts: request.maximumFacts), sourceAccess: shaped.sourceAccess)
            let qualification = FactQualificationRequest(source: qualifying,
                packageID: qualifier.packageID, providerRecipeID: qualifier.providerRecipeID,
                taskRecipeID: qualifier.taskRecipeID)
            let result: Result<FactQualificationResult, FactExtractionError>
            do { result = .success(try await qualifier.qualify(qualification)) }
            catch { result = .failure((error as? FactExtractionError) ?? .inferenceFailed(String(describing: error))) }
            let plan = FactQualificationRouter.plan(request: qualification, result: result, policy: policy)
            if plan.disposition == .negative, shaped.shapeIDs.count == FactShapeCatalog.shapes.count, chunk.span.start == 0, chunk.span.startUTF8Byte == 0,
               chunk.span.endUTF8Byte == source.content.utf8.count, let qualified = plan.qualificationResult {
                let disposition = try? await FactQualificationDerivation.publishNegative(
                    estateID: estateID, source: source, qualifier: qualifier, policy: policy,
                    result: qualified, languageHint: languageHint, storage: storage, now: now)
                if disposition == DerivationDisposition.accepted {
                    return .init(shapedResult: nil, excludedShapeIDs: [], qualificationWorkKey: nil, filteredNegative: true)
                }
            }
            routed = plan.extractionRequest ?? shaped
            // Classification subdivisions must not enlarge generation's budget; the
            // source's access posture is the source's, whatever the plan rebuilt.
            routed = ShapedFactRequest(request: routed.request,
                sourceRevision: routed.sourceRevision, catalogID: routed.catalogID,
                shapeIDs: routed.shapeIDs, languageHint: routed.languageHint,
                attribution: routed.attribution, sourceContext: routed.sourceContext,
                workBudget: shaped.workBudget, sourceAccess: shaped.sourceAccess)
            if plan.disposition == .positive && plan.coverageComplete {
                let unrouted = shaped.shapeIDs.filter { !Set(routed.shapeIDs).contains($0) }
                if !unrouted.isEmpty {
                    // The fact result may exclude a shape only by citing a
                    // durable decision accepted here: a chunk qualification
                    // for exactly the unrouted shapes over this chunk's bytes.
                    // The typed publisher refuses a citation of anything not
                    // accepted, so without an accepted receipt every shape is
                    // extracted.
                    let saved = try? await FactQualificationDerivation.publishExclusions(estateID: estateID,
                        source: source, qualifier: qualifier, policy: policy, languageHint: languageHint,
                        storage: storage, now: now, shapes: unrouted,
                        scope: SourceByteRange(start: chunk.span.startUTF8Byte, end: chunk.span.endUTF8Byte))
                    if let saved, saved.disposition == .accepted {
                        excluded = unrouted
                        qualificationWorkKey = saved.digest
                    } else {
                        routed = shaped
                    }
                }
            }
        }
        guard let shapedExtractor = extractor as? any ShapedFactExtractor else {
            return .init(shapedResult: nil, excludedShapeIDs: [], qualificationWorkKey: nil, filteredNegative: false)
        }
        return .init(shapedResult: try await shapedExtractor.extractShaped(routed),
            excludedShapeIDs: excluded, qualificationWorkKey: qualificationWorkKey, filteredNegative: false)
    }
    /// The shaped request `route` hands the extractor for `request` over
    /// `source`; the fact batch's prefetch builds its requests here too, so a
    /// prefetched stage answers exactly the request the loop later makes.
    static func shapedRequest(estateID: String, source: Drawer, request: FactExtractionRequest,
                              extractor: any FactExtractor, languageHint: String?) throws -> ShapedFactRequest {
        let selfSelecting = (extractor as? any ShapedFactExtractor)?.selectsTemplates == true
        let revision = FactDerivationAdapter.sourceRevision(estateID: estateID, source: source)
        let inputLimit = (extractor as? any ShapedFactExtractor)?.shapeCapabilities()
            .map(\.maximumInputTokens).max() ?? 1024
        let shapeIDs = supportedShapes(extractor)
        guard !shapeIDs.isEmpty else { throw FactExtractionError.invalidRequest("provider declares no supported catalog shapes") }
        // eventTime is the stored authorship/event clock, never the ingestion clock.
        // addedBy identifies the filing process, not the speaker; leave speaker unset.
        let context = selfSelecting ? String(decoding: try JSONSerialization.data(withJSONObject:
            ["conversation_date": conversationDate(source.eventTime)], options: [.sortedKeys]), as: UTF8.self) : nil
        return ShapedFactRequest(request: request,
            sourceRevision: FactSourceRevision(estateID: revision.estateID,
                sourceID: revision.sourceID, contentDigest: revision.contentDigest,
                contextRevision: revision.contextRevision),
            shapeIDs: shapeIDs, languageHint: languageHint, sourceContext: context,
            workBudget: .init(maximumInputTokens: inputLimit, maximumChunks: selfSelecting ? max(1, request.sourceText.unicodeScalars.count) : 1,
                maximumFacts: request.maximumFacts),
            sourceAccess: sourceAccess(source))
    }

    /// The source drawer's access posture for the judge's sensitivity gate
    /// (`FactSourceAccess`): its adjective sensitivity (bits 6-11) and
    /// exportability (bits 12-17) and its capture-time sensitivity
    /// (provenance bits 30-35) as raw values, and whether it is vault-class:
    /// operational bit 30 (`Drawer.isVaultClass`), which vault import writes,
    /// or LocusKit's vault-import rule (`Drawer.isVaultSourced`), so an
    /// unmarked vault drawer (synced from an older peer, imported before the
    /// upgrade step ran, or on a PostgreSQL estate, which gets no repair step)
    /// is refused too (ruling R1 A). Bit 18, the reserved locked zone, is not
    /// read. The raw fields, not the adjective accessors: an accessor
    /// decodes an unknown sensitivity raw as secret (and an unknown
    /// exportability raw as private), so the raw value is lost.
    /// FactExtractionKit decides on the raw value and admits only 0 and 16 as
    /// sensitivity, so a value it does not know is refused.
    static func sourceAccess(_ drawer: Drawer) -> FactSourceAccess {
        FactSourceAccess(sensitivity: Int(BitField.extractField(drawer.adjectiveBitmap, shift: 6, width: 6)),
                         exportability: Int(BitField.extractField(drawer.adjectiveBitmap, shift: 12, width: 6)),
                         provenanceSensitivity: Int(BitField.extractField(drawer.provenance, shift: 30, width: 6)),
                         vaultClass: drawer.isVaultSourced)
    }

    /// A drawer's eventTime as the `conversation_date` the self-selecting extractor
    /// reads, written through PersistenceKit's `ISO8601.string(from:)` codec:
    /// proleptic Gregorian ISO 8601 UTC with a millisecond fraction and `Z`,
    /// clamped to 0001..9999 (`2025-04-07T18:20:00.000Z`).
    static func conversationDate(_ eventTime: Date) -> String {
        ISO8601.string(from: eventTime)
    }

    static func supportedShapes(_ extractor: any FactExtractor) -> [String] {
        guard let shaped = extractor as? any ShapedFactExtractor else { return FactShapeCatalog.shapes.map(\.id) }
        let supported = Set(shaped.shapeCapabilities().flatMap(\.shapeIDs))
        return FactShapeCatalog.shapes.filter { supported.contains($0.id) }.map(\.id)
    }

}
