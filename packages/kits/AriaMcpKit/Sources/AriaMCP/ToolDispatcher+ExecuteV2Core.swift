// One function body (executeV2Core) of about 280 lines, with its private
// request-argument helper beside it; splitting it would change its logic, so
// this file stays over the 150-line limit.

import AriaMCPWire

import Foundation
import CognitionKit
import ContextDistillLib
import EideticLib
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LatticeLib
import LocusKit
import MootProductIdentity
import SubstrateML
import VaultKit
import ServingLib
// Scoped imports: pull ONLY the lifecycle-cluster classifier from
// SubstrateTypes. A blanket `import SubstrateTypes` collides with LocusKit
// on `LatticeAnchor.udc` (both modules export `LatticeAnchor`), so we import
// just the two enums the fact-timeline tag needs.
import enum SubstrateTypes.RowState
import enum SubstrateTypes.RowStateCluster
// Timing derivation: scoped imports for the same LatticeAnchor-collision
// reason as above — the tool needs only the pure engine and its input tuple,
// plus the HLC cursor type for audit paging.
import struct SubstrateTypes.HLC
import struct NeuronKit.TimingAuditEvent
import func NeuronKit.deriveTimings

extension ToolDispatcher {
    /// All v2 business logic: service setup, the tool dispatch switch, and
    /// error projection. Separate from `dispatchV2` so coaching can wrap it
    /// at the choke point without injecting per tool arm.
    func executeV2Core(_ request: AriaSurfaceRequest) async -> JSONValue {
        let now = benchClock.now()
        let live = await sensitivityUnlockLedger.liveGrant(now: now)
        let sensitivityGrant = live?.ceiling
        let maximumSensitivity = sensitivityGrant ?? .elevated
        let memoryOperations = AriaV2MemoryOperations(
            backend: AriaV2GeniusLocusMemoryBackend(kit: kit, handle: handle),
            context: .init(
                estateID: handle.estateUUID,
                callerID: serverIdentity,
                serverIdentity: serverIdentity,
                now: { now },
                maximumSensitivity: maximumSensitivity,
                recallOrigin: posture.recallOrigin,
                usageLedger: AriaV2SurfacedRecallUsageLedger(
                    surfaced: recallLedger, kit: kit, handle: handle, posture: posture),
                // Carry the un-collapsed grant ceiling (not `maximumSensitivity`,
                // which is already `sensitivityGrant ?? .elevated` above and so
                // cannot distinguish "no grant" from "a grant that ceilings at
                // elevated") so the sensitivity-read-under-grant audit can tell
                // whether a restricted/secret row's admission actually depended
                // on a live grant.
                // `grantID` names that grant in each audit row and failure line.
                grantCeiling: sensitivityGrant,
                grantID: live?.grantID
            ),
            referenceExpansionLimits: referenceExpansionLimits
        )
        let knowledgeJournal = AriaV2KnowledgeJournalService(
            backend: AriaV2GeniusLocusKnowledgeJournalBackend(kit: kit, handle: handle),
            context: memoryOperations.context)
        let contradictions = AriaV2ContradictionsService(
            kit: kit, handle: handle,
            context: .init(estateID: handle.estateUUID, callerBinding: serverIdentity,
                           authorizationRevision: "selected-v2-public"),
            references: contradictionReferences,
            now: { now })
        let estateDiagnostics = AriaV2EstateDiagnostics(
            provider: AriaV2GeniusLocusEstateDiagnosticsProvider(kit: kit, handle: handle),
            context: .init(
                estateID: handle.estateUUID,
                estateName: handle.estateName,
                callerID: serverIdentity,
                serverIdentity: serverIdentity,
                sessionID: "selected-v2-public",
                buildSerial: buildSerial,
                versionSkewAdvisory: versionSkewAdvisory,
                updateAdvisoryProvider: updateAdvisoryProvider,
                now: { now }))
        let cognitionCatalog = AriaV2CognitionCatalogService(
            estateID: handle.estateUUID,
            callableToolNames: Set(effectiveRegistry.operations.map(\.publicName)),
            buildID: buildSerial,
            capabilityDigest: capabilityDigest,
            projectedTools: ToolProjection.tools())
        let memoryMutations = AriaV2MemoryMutations(
            kit: kit, handle: handle, context: memoryOperations.context)
        let recallLens = AriaV2RecallLensService(
            authority: AriaV2GeniusLocusRecallLensAuthority(
                kit: kit, handle: handle, now: now, referenceExpansionLimits: referenceExpansionLimits))
        let lensLower = AriaV2LensLowerService(
            authority: AriaV2GeniusLocusLensLowerAuthority(kit: kit, handle: handle),
            // A comparison lens (moot_lens_overlap, moot_lens_divergence) may
            // read a second estate only when it is one of the dispatcher's
            // registered estates, the same peer registry the orchestration
            // federation sources below are built from. An estate merely open
            // in the kit (a resident mount) is deliberately absent: mounts are
            // never passed to `registering(_:)`, so they stay unaddressable
            // here too. The lower authority still refuses the serving estate.
            context: .init(estateID: handle.estateUUID, now: now,
                           comparisonHandles: estates))
        let orchestration = AriaV2Orchestration(
            provider: AriaV2GeniusLocusOrchestrationProvider(
                kit: kit,
                handle: handle,
                // Bind typed federation to the dispatcher-owned local peer
                // registry. The lower adapter excludes this requester before
                // reaching GLK's grant gate, so self recall cannot become a
                // federated success.
                federationSources: estates.values.sorted {
                    $0.estateUUID.uuidString < $1.estateUUID.uuidString
                }),
            context: .init(
                estateID: handle.estateUUID,
                serverIdentity: serverIdentity,
                sessionID: "selected-v2-public",
                now: { now }))
        let dream = AriaV2Dream.Service(
            authority: DispatcherV2DreamAuthority(
                handle: handle, callerBinding: serverIdentity, now: now),
            lower: AriaV2Dream.GeniusLocusLower(kit: kit))
        let dataMobility = AriaV2DataMobility(
            authority: AriaV2SelectedDataMobilityAuthority(
                lifecycle: AriaV2VaultLifecycleAuthority(
                    jobRegistry: jobRegistry, kit: kit, handle: handle,
                    selectedEstateID: handle.estateUUID),
                direct: AriaV2GeniusLocusDataMobilityAuthority(
                    kit: kit, handle: handle, selectedEstateID: handle.estateUUID,
                    now: now, serverIdentity: serverIdentity,
                    maximumSensitivity: maximumSensitivity,
                    grantID: live?.grantID, grantLive: sensitivityGrant != nil)))

        do {
            switch request {
            case .help(let helpRequest):
                return AriaV2HelpService(
                    registry: effectiveRegistry, buildID: buildSerial).render(helpRequest)
            case .fileMemory(let fileRequest):
                return try await memoryOperations.file(fileRequest)
            case .memorySearch(let searchRequest):
                return try await memoryOperations.search(searchRequest)
            case .memoryList(let listRequest):
                let authority = DispatcherV2MemoryListAuthorizationAuthority(
                    estateID: handle.estateUUID,
                    callerID: serverIdentity)
                let service = AriaV2MemoryListService(
                    provider: AriaV2MemoryListProductionSnapshotProvider(
                        kit: kit,
                        handle: handle,
                        authorizationAuthority: authority),
                    cursorSession: v2MemoryListCursorSession,
                    defaultEstateID: handle.estateUUID,
                    authorization: .init(
                        callerID: authority.state.callerID,
                        contextID: authority.state.contextID,
                        policyVersion: authority.state.policyVersion),
                    now: { now })
                return try await service.list(listRequest)
            case .memoryGet(let getRequest):
                return try await memoryOperations.get(getRequest)
            case .transcriptRecall(let transcriptRequest):
                let service = AriaV2TranscriptRecallService(
                    backend: AriaV2GeniusLocusTranscriptRecallBackend(kit: kit, handle: handle),
                    context: memoryOperations.context)
                return try await service.recall(transcriptRequest)
            case .similarRecall(let similarRequest):
                let service = AriaV2SimilarRecallService(
                    backend: AriaV2GeniusLocusSimilarRecallBackend(kit: kit, handle: handle),
                    context: memoryOperations.context)
                return try await service.recall(similarRequest)
            case .recallLens(let request):
                if AriaV2LensLower.supported.contains(request.operation) {
                    return try await lensLower.execute(request)
                }
                return try await recallLens.execute(
                    tool: request.operation.rawValue,
                    arguments: .object(request.arguments))
            case .synthesize(let request):
                return try await orchestration.synthesize(request)
            case .dream(let request):
                return try await dream.execute(request)
            case .migrationRun(let request):
                return try await orchestration.runMigration(request)
            case .migrationConfirm(let request):
                return try await orchestration.confirmMigration(request)
            case .federatedRecall(let request):
                return try await orchestration.federatedSearch(request)
            case .huntContradictions(let request):
                return try await contradictions.hunt(request)
            case .proposeContradictions(let request):
                return try await contradictions.propose(request)
            case .connectionSearch(let request):
                return try await knowledgeJournal.connectionSearch(request)
            case .connectionMap(let request):
                return try await knowledgeJournal.connectionMap(request)
            case .connectionProposals(let request):
                return try await knowledgeJournal.connectionProposals(request)
            case .fileFact(let request):
                return try await knowledgeJournal.fileFact(request)
            case .factSearch(let request):
                return try await knowledgeJournal.factSearch(request)
            case .retireFact(let request):
                return try await knowledgeJournal.retireFact(request)
            case .reviewFact(let request):
                return try await knowledgeJournal.reviewFact(request)
            case .factTimeline(let request):
                return try await knowledgeJournal.factTimeline(request)
            case .writeJournal(let request):
                return try await knowledgeJournal.writeJournal(request)
            case .readJournal(let request):
                return try await knowledgeJournal.readJournal(request)
            case .monitoringSet(let monitoringRequest):
                let result = await AriaV2MonitoringSet.execute(
                    monitoringRequest, monitoringControl: monitoringControl)
                return AriaV2MonitoringSet.render(
                    result,
                    buildID: buildSerial,
                    capabilityDigest: capabilityDigest)
            case .recallSettingStatus(let request):
                let result = await AriaV2RecallSettings.execute(request, kit: kit)
                return AriaV2RecallSettings.render(
                    result, setting: request.setting,
                    tool: request.setting.statusToolName, effect: .read,
                    buildID: buildSerial,
                    capabilityDigest: capabilityDigest)
            case .recallSettingSet(let request):
                let result = await AriaV2RecallSettings.execute(request, kit: kit)
                return AriaV2RecallSettings.render(
                    result, setting: request.setting,
                    tool: request.setting.setToolName, effect: .write,
                    buildID: buildSerial,
                    capabilityDigest: capabilityDigest)
            case .jevJudgeStatus(let request):
                let result = await AriaV2JevJudge.execute(request, kit: kit, handle: handle)
                return AriaV2JevJudge.render(result, tool: AriaV2JevJudge.statusToolName, effect: .read,
                    buildID: buildSerial, capabilityDigest: capabilityDigest)
            case .jevJudgeSet(let request):
                let result = await AriaV2JevJudge.execute(request, kit: kit, handle: handle)
                return AriaV2JevJudge.render(result, tool: AriaV2JevJudge.setToolName, effect: .write,
                    buildID: buildSerial, capabilityDigest: capabilityDigest)
            case .factQualityLevelStatus(let request):
                let result = await AriaV2FactQualityLevel.execute(request, kit: kit, handle: handle)
                return AriaV2FactQualityLevel.render(result, tool: AriaV2FactQualityLevel.statusToolName, effect: .read,
                    buildID: buildSerial, capabilityDigest: capabilityDigest)
            case .factQualityLevelSet(let request):
                let result = await AriaV2FactQualityLevel.execute(request, kit: kit, handle: handle)
                return AriaV2FactQualityLevel.render(result, tool: AriaV2FactQualityLevel.setToolName, effect: .write,
                    buildID: buildSerial, capabilityDigest: capabilityDigest)
            case .monitoringStatus(let request):
                let result = await AriaV2MonitoringInspection.execute(
                    request, monitoringControl: monitoringControl)
                return AriaV2MonitoringInspection.render(
                    result,
                    buildID: buildSerial,
                    capabilityDigest: capabilityDigest)
            case .estatePing:
                return try await estateDiagnostics.ping(arguments: requestArguments(request))
            case .estateStatus:
                return try await estateDiagnostics.status(arguments: requestArguments(request))
            case .estateMap:
                return try await estateDiagnostics.map(arguments: requestArguments(request))
            case .drainStatus:
                return try await estateDiagnostics.drainStatus(arguments: requestArguments(request))
            case .rebuildStatus:
                return try await estateDiagnostics.rebuildStatus(arguments: requestArguments(request))
            case .timingReport:
                return try await estateDiagnostics.timingReport(arguments: requestArguments(request))
            case .listLenses(let request):
                return try cognitionCatalog.lenses(request)
            case .listRecipes(let request):
                return try await cognitionCatalog.recipes(request, signals: kit.signalCapabilities(handle))
            case .updateMemory(let request):
                return try await memoryMutations.update(request)
            case .withdrawMemory(let request):
                return try await memoryMutations.withdraw(request)
            case .eraseMemory(let request):
                return try await memoryMutations.erase(request)
            case .confirmMemory(let request):
                return try await memoryMutations.confirm(request)
            case .moveMemory(let request):
                return try await memoryMutations.move(request)
            case .linkMemories(let request):
                return try await memoryMutations.link(request)
            case .reviewTunnel(let request):
                return try await memoryMutations.review(request)
            case .dataMobility(let request):
                return try await dataMobility.execute(request)
            }
        } catch let error as JSONRPCError where error.code == JSONRPCErrorCode.invalidParams {
            // A SYNTAX ERROR is the CALLER's to fix, so it is reported as one
            // rather than as `operation_failed`, which reads as an estate
            // problem and invites a retry that cannot succeed. The message
            // carries the offending argument and its value; `retryable: false`
            // says plainly that sending the same call again will not help.
            return AriaV2Envelope.refusal(
                tool: request.toolName,
                error: .init(code: "invalid_argument", message: error.message, retryable: false)
            )
        } catch let error as JSONRPCError {
            return AriaV2Envelope.refusal(
                tool: request.toolName,
                error: .init(code: "operation_failed", message: error.message, retryable: false)
            )
        } catch {
            return AriaV2Envelope.refusal(
                tool: request.toolName,
                error: .init(code: "operation_failed", message: String(describing: error), retryable: false)
            )
        }
    }

    private func requestArguments(_ request: AriaSurfaceRequest) -> JSONValue {
        switch request {
        case .estatePing(let request), .estateStatus(let request), .estateMap(let request), .drainStatus(let request), .rebuildStatus(let request), .timingReport(let request):
            if let estateID = request.estateID {
                return .object(["estate_id": .string(estateID.uuidString)])
            }
            return .object([:])
        default:
            return .object([:])
        }
    }
}
