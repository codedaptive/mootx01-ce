// FirstPartyProviderExecutor+DispatchAdmitted.swift
//
// Over 150 lines on purpose: `dispatchAdmitted` is one function body of about
// 200 lines (admission, session binding, policy gate and the per-tool switch),
// and dividing it would change its logic. Its helpers are in
// `FirstPartyProviderExecutor+DispatchHelpers.swift`.
import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib

extension FirstPartyProviderExecutor {
    func dispatchAdmitted(
        name: String,
        arguments: JSONValue,
        context call: FirstPartyProviderCallContext
    ) async throws -> JSONValue {
        guard FirstPartyProviderCatalog.registry.operation(named: name) != nil else {
            throw JSONRPCError(code: JSONRPCErrorCode.methodNotFound, message: "Method not found: \(name)")
        }
        guard let arguments = arguments.objectValue else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: "tools/call arguments must be an object")
        }
        try FirstPartyProviderCatalog.validateArguments(name: name, arguments: arguments)
        // Refused by name before any estate, session or policy check, as on the public lane; nothing is written.
        if let frozen = posture.frozenRefusal(tool: name) { return AriaV2Envelope.refusal(tool: name, error: frozen) }
        guard let executorContext else {
            return refusal(name, code: "provider_unavailable", message: "The authenticated provider is not attached to a resident estate.")
        }

        let estateSession: FirstPartyProviderEstateSession
        do {
            estateSession = try await executorContext.currentEstateSession()
        } catch {
            return refusal(name, code: "estate_unavailable", message: "The selected estate is not available to this caller.")
        }
        guard estateSession.handle.estateUUID == call.estateIdentifier,
              await estateSession.kit.mountState(for: estateSession.handle) == .mounted else {
            return refusal(name, code: "estate_unavailable", message: "The selected estate is not available to this caller.")
        }

        let sessionKey = call.sessionIdentifier.map { String(format: "%02x", $0) }.joined()
        let state: SessionState
        if let existing = sessions[sessionKey] {
            guard existing.instanceID == call.instanceIdentifier,
                  existing.estateID == call.estateIdentifier else {
                return refusal(name, code: "caller_mismatch", message: "The authenticated caller context no longer matches this session.")
            }
            state = existing
        } else {
            let fresh = SessionState(instanceID: call.instanceIdentifier, estateID: call.estateIdentifier)
            sessions[sessionKey] = fresh
            state = fresh
        }

        let now = Date()
        // Every tool runs under this caller id, except `moot_update_memory`,
        // `moot_confirm_memory` and `moot_review_tunnel` for a trusted-user
        // session at `.noGrant`, which decide as the user (`reviewContext`).
        let callerID = "first-party:\(sessionKey)"
        let callerRequestsExportable = arguments["filter"]?.stringValue == "exportable"
            && (name == "moot_memory_search" || name == "moot_recall_precise")
        let exportableOnly = call.recallPolicy.exportability == .exportableOnly
            || callerRequestsExportable
        var loweredArguments = arguments
        if callerRequestsExportable { loweredArguments.removeValue(forKey: "filter") }
        // The target v2 recall adapter takes this policy from its typed request
        // grammar; it cannot be widened by a caller-supplied filter.
        if exportableOnly, name == "moot_recall_precise" {
            loweredArguments["filter"] = .string("exportable")
        }
        let memoryContext = AriaV2MemoryOperationContext(
            estateID: call.estateIdentifier,
            callerID: callerID,
            serverIdentity: FirstPartyProviderCatalog.providerName,
            now: { now },
            maximumSensitivity: call.recallPolicy.maximumSensitivity,
            exportableOnly: exportableOnly,
            recallOrigin: posture.recallOrigin,
            usageLedger: AriaV2SurfacedRecallUsageLedger(
                surfaced: state.recallLedger, kit: estateSession.kit,
                handle: estateSession.handle, posture: posture))

        // Every read whose present lower adapter cannot prove both policy axes
        // is closed under a restrictive policy.  This is deliberately a refusal
        // rather than a best-effort redaction: callers must not discover that a
        // sensitive/exportability-filtered row exists through facts, journals,
        // lenses, or aggregate diagnostics.  The user's decisions (tunnel
        // review, `moot_confirm_memory`, and `moot_update_memory` accept or
        // confirm) are closed too: `reviewContext` binds the user only at
        // `.noGrant`, so a narrowed call must not settle them.
        if restrictive(call.recallPolicy), isFirstPartyUserDecision(name: name, arguments: arguments) || [
            "moot_memory_list", "moot_fact_search", "moot_read_journal",
            "moot_list_lenses", "moot_lens_keystones", "moot_lens_theme_weather",
            "moot_lens_cohesion", "moot_lens_contradiction", "moot_lens_drift",
            "moot_estate_status", "moot_drain_status", "moot_rebuild_status", "moot_timing_report",
            "moot_file_fact", "moot_retire_fact",
            "moot_review_fact", "moot_connection_proposals",
        ].contains(name) {
            return refusal(name, code: "recall_policy_restricted", message: "The active recall policy does not permit this operation.")
        }

        let memoryBackend = AriaV2GeniusLocusMemoryBackend(kit: estateSession.kit, handle: estateSession.handle)
        let memory = AriaV2MemoryOperations(backend: memoryBackend, context: memoryContext,
                                          referenceExpansionLimits: referenceExpansionLimits)
        let mutations = AriaV2MemoryMutations(kit: estateSession.kit, handle: estateSession.handle, context: memoryContext)
        let userDecisions = AriaV2MemoryMutations(
            kit: estateSession.kit, handle: estateSession.handle, context: call.reviewContext(memoryContext))
        let journal = AriaV2KnowledgeJournalService(
            backend: AriaV2GeniusLocusKnowledgeJournalBackend(kit: estateSession.kit, handle: estateSession.handle),
            context: memoryContext)
        let diagnostics = AriaV2EstateDiagnostics(
            provider: AriaV2GeniusLocusEstateDiagnosticsProvider(kit: estateSession.kit, handle: estateSession.handle),
            context: .init(estateID: call.estateIdentifier, estateName: estateSession.handle.estateName,
                           callerID: callerID, serverIdentity: FirstPartyProviderCatalog.providerName,
                           sessionID: sessionKey, buildSerial: FirstPartyProviderCatalog.contractVersion, now: { now }))

        do {
            switch name {
            case "moot_file_memory": return try await memory.file(arguments: .object(arguments))
            case "moot_memory_get": return try await memory.get(arguments: .object(arguments))
            case "moot_memory_search": return try await memory.search(arguments: .object(loweredArguments))
            case "moot_memory_list":
                let auth = listAuthorization(estateID: call.estateIdentifier, callerID: callerID, policy: call.recallPolicy)
                let service = AriaV2MemoryListService(
                    provider: AriaV2MemoryListProductionSnapshotProvider(kit: estateSession.kit, handle: estateSession.handle, authorizationAuthority: ListAuthority(state: auth)),
                    cursorSession: state.cursorSession, defaultEstateID: call.estateIdentifier,
                    authorization: .init(callerID: auth.callerID, contextID: auth.contextID, policyVersion: auth.policyVersion), now: { now })
                return try await service.list(arguments: .object(arguments))
            case "moot_update_memory": return try await userDecisions.update(arguments: .object(normalizeMutationArguments(name: name, arguments)))
            case "moot_withdraw_memory": return try await mutations.withdraw(arguments: .object(normalizeMutationArguments(name: name, arguments)))
            case "moot_erase_memory": return try await mutations.erase(arguments: .object(normalizeMutationArguments(name: name, arguments)))
            case "moot_confirm_memory": return try await userDecisions.confirm(arguments: .object(normalizeMutationArguments(name: name, arguments)))
            case "moot_move_memory":
                var normalized = normalizeMutationArguments(name: name, arguments)
                // `validateArguments` already required exactly one of `id`/`memory_id`, as a string with the
                // 8-4-4-4-12 UUID shape, and `normalizeMutationArguments` renamed `id`, so `memory_id` decodes
                // here and the stored wing is looked up for every move without a wing. The `try?` only keeps
                // this total: an undecodable `memory_id` would go on to `mutations.move`, whose decoder reports it.
                if normalized["wing"] == nil, let memoryID = try? AriaV2ArgumentDecoder(
                    .object(["memory_id": normalized["memory_id"] ?? .null]), allowedKeys: ["memory_id"]
                ).requireUUID("memory_id") {
                    let records: [AriaV2MemoryRecord]
                    do {
                        records = try await memoryBackend.get(
                            .init(memoryIDs: [memoryID], depth: .full, estateID: nil), context: memoryContext)
                    } catch is AriaV2MemoryPlacementUnavailable {
                        return refusal(name, code: "mutation_unavailable", message: "The requested mutation is unavailable in the selected estate.")
                    }
                    guard let current = records.first(where: { $0.isAuthorized }) else {
                        return refusal(name, code: "mutation_unavailable", message: "The requested mutation is unavailable in the selected estate.")
                    }
                    normalized["wing"] = .string(current.wing)
                }
                return try await mutations.move(arguments: .object(normalized))
            case "moot_link_memories": return try await mutations.link(arguments: .object(arguments))
            case "moot_review_tunnel":
                return try await userDecisions.review(arguments: .object(normalizeMutationArguments(name: name, arguments)))
            case "moot_file_fact": return try await journal.fileFact(arguments: .object(arguments))
            case "moot_fact_search":
                // Exact selectors are a fixed-provider capability. Remove them
                // before entering the selected-public decoder so this does not
                // widen the public v2 grammar or its Swift/Rust parity.
                var publicArguments = arguments
                let sourceIDExact = publicArguments.removeValue(forKey: "source_id_exact")?.stringValue
                let subjectExact = publicArguments.removeValue(forKey: "subject_exact")?.stringValue
                return try await journal.factSearch(
                    arguments: .object(publicArguments),
                    sourceIDExact: sourceIDExact,
                    subjectExact: subjectExact?.isEmpty == true ? nil : subjectExact
                )
            case "moot_retire_fact": return try await journal.retireFact(arguments: .object(normalizeMutationArguments(name: name, arguments)))
            case "moot_review_fact": return try await journal.reviewFact(arguments: .object(arguments))
            case "moot_connection_proposals": return try await journal.connectionProposals(arguments: .object(arguments))
            case "moot_read_journal": return try await journal.readJournal(arguments: .object(arguments))
            case "moot_recall_precise", "moot_lens_keystones", "moot_lens_theme_weather", "moot_lens_cohesion", "moot_lens_contradiction", "moot_lens_drift":
                let request = try AriaV2RecallLensRequest(tool: name, arguments: .object(loweredArguments))
                var lensFilters: [Filter] = [.sensitivityAtMost(call.recallPolicy.maximumSensitivity)]
                if exportableOnly { lensFilters.append(.exportable) }
                let lower = AriaV2LensLowerService(
                    authority: AriaV2GeniusLocusLensLowerAuthority(kit: estateSession.kit, handle: estateSession.handle),
                    context: .init(
                        estateID: call.estateIdentifier, now: now,
                        authorizationFrame: .init(filterChain: lensFilters, hydrationLevel: .bitmapOnly),
                        maximumSensitivity: call.recallPolicy.maximumSensitivity,
                        exportableOnly: exportableOnly))
                if AriaV2LensLower.supported.contains(request.operation) { return try await lower.execute(request) }
                let recall = AriaV2RecallLensService(
                    authority: AriaV2GeniusLocusRecallLensAuthority(
                        kit: estateSession.kit,
                        handle: estateSession.handle,
                        authorizationFilter: .all(lensFilters),
                        now: now,
                        referenceExpansionLimits: referenceExpansionLimits
                    )
                )
                return try await recall.execute(tool: name, arguments: .object(loweredArguments))
            case "moot_list_lenses":
                let request = try AriaV2CognitionCatalogRequest(arguments: .object(arguments))
                return try AriaV2CognitionCatalogService(estateID: call.estateIdentifier,
                    callableToolNames: Set(FirstPartyProviderCatalog.registry.operations.map(\.publicName)),
                    buildID: FirstPartyProviderCatalog.contractVersion,
                    capabilityDigest: FirstPartyProviderCatalog.capabilityDigest,
                    projectedTools: FirstPartyProviderCatalog.projectedTools).lenses(request)
            case "moot_estate_status": return try await diagnostics.status(arguments: .object(arguments))
            case "moot_drain_status": return try await diagnostics.drainStatus(arguments: .object(arguments))
            case "moot_rebuild_status": return try await diagnostics.rebuildStatus(arguments: .object(arguments))
            case "moot_timing_report": return try await diagnostics.timingReport(arguments: .object(arguments))
            default: throw JSONRPCError(code: JSONRPCErrorCode.methodNotFound, message: "Method not found: \(name)")
            }
        } catch let error as JSONRPCError {
            return refusal(name, code: "operation_failed", message: error.message)
        } catch {
            return refusal(name, code: "operation_failed", message: String(describing: error))
        }
    }
}
