import Foundation
import GeniusLocusKit
import LocusKit

/// Fact filing, retirement and review.
extension AriaV2GeniusLocusKnowledgeJournalBackend {
    public func fileFact(_ request: AriaV2FileFactRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2KnowledgeFact {
        try validateEstate(request.estateID, context: context)
        var storedSourceID = ""
        // The source is audited before the fact is written, so a failed audit
        // refuses as an above-ceiling source does and writes nothing; the
        // projection after the write shares this gate and never audits the
        // source again.
        var gate = ReadUnderGrantReadGate(handle: handle, context: context)
        if let sourceMemoryID = request.sourceMemoryID {
            let source = try await kit.getDrawers(in: handle, 
                ids: LocusID.spellings(sourceMemoryID),
                hydrationLevel: .structured)
            let sourceKey = LocusID.key(sourceMemoryID.uuidString)
            let writer = ReadUnderGrantWriter(kit: kit, handle: handle, now: context.now())
            guard let admitted = source.first(where: {
                LocusID.key($0.id) == sourceKey &&
                    $0.adjectiveSensitivity.rawValue <= context.maximumSensitivity.rawValue
            }), await !gate.admit([admitted], write: writer.write).isEmpty else {
                throw AriaV2KnowledgeJournalBackendFailure.refusal(.init(
                    code: "source_unavailable",
                    message: "The supplied source memory is not available to this caller.",
                    retryable: false))
            }
            storedSourceID = admitted.id
        }
        let fact = try await kit.captureKGFact(
            handle,
            subject: request.subject,
            predicate: request.predicate,
            object: request.object,
            sourceDrawerID: storedSourceID,
            addedBy: context.serverIdentity,
            now: request.eventTime ?? context.now())
        guard let projected = try await factProjections([fact], context: context, limit: 1, gate: &gate).first else {
            throw AriaV2KnowledgeJournalBackendFailure.refusal(.init(
                code: "source_unavailable", message: "The supplied source memory is not available to this caller.",
                retryable: false))
        }
        return projected
    }

    public func retireFact(_ request: AriaV2RetireFactRequest, context: AriaV2MemoryOperationContext) async throws {
        try validateEstate(request.estateID, context: context)
        let facts = try await kit.recallKGFacts(handle)
        let visible = try await visibleFacts(facts, context: context)
        let factKey = LocusID.key(request.factID.uuidString)
        guard let storedID = visible.first(where: { LocusID.key($0.id) == factKey })?.id else {
            throw AriaV2InvalidArgument(
                code: "fact_unavailable", path: "fact_id",
                message: "The target fact is not available to this caller."
            ).jsonRPCError
        }
        // changedBy comes from serverIdentity, the entry point's identity: the hosting
        // binary on the public lane, `FirstPartyProvider` on the first-party lane.
        // reason is forwarded from the caller's request; optionalNonEmpty applies, no length cap.
        try await kit.retireKGFact(handle, rowID: storedID, changedBy: context.serverIdentity, reason: request.reason, now: context.now())
    }

    public func reviewFact(_ request: AriaV2ReviewFactRequest, context: AriaV2MemoryOperationContext) async throws {
        try validateEstate(request.estateID, context: context)
        let visible = try await visibleFacts(try await kit.recallKGFacts(handle), context: context)
        let factKey = LocusID.key(request.factID.uuidString)
        guard let storedID = visible.first(where: { LocusID.key($0.id) == factKey })?.id else {
            throw AriaV2InvalidArgument(
                code: "fact_unavailable", path: "fact_id",
                message: "The target fact is not available to this caller."
            ).jsonRPCError
        }
        do {
            // changedBy is serverIdentity, the entry point's identity: the hosting binary
            // on the public lane, `FirstPartyProvider` on the first-party lane, as for retire.
            switch request.decision {
            case .accept:
                try await kit.acceptKGFact(handle, rowID: storedID, changedBy: context.serverIdentity, now: context.now())
            case .decline:
                try await kit.declineKGFact(handle, rowID: storedID, changedBy: context.serverIdentity,
                                            note: request.note, now: context.now())
            }
        } catch GeniusLocusKitError.factNotProvisional {
            // A refusal, not an argument error: the call is well formed and names a visible
            // fact, but that fact has no review pending. Nothing was written.
            throw AriaV2KnowledgeJournalBackendFailure.refusal(.init(
                code: "fact_not_provisional",
                message: "The target fact is not awaiting review: only a provisional extracted fact can be accepted or declined.",
                retryable: false))
        }
    }
}
