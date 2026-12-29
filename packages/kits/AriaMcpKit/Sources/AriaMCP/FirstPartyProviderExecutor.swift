// FirstPartyProviderExecutor.swift
import AriaMCPWire
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import MootProductIdentity
import ServingLib

/// The implementation of the fixed first-party contract, run by the daemon and
/// by `FirstPartyInProcessProvider` in the process that owns the estate.
///
/// This actor is intentionally independent of `ToolDispatcher`: public-v2
/// selection, public capability flags, and the selected-public caller binding
/// never enter this route.  One actor lives for the resident process and keeps
/// cursor and recall-ledger state per first-party session: an authenticated
/// transport session, or the single owner session `FirstPartyInProcessProvider`
/// mints for the process that owns the estate.  `moot_update_memory`,
/// `moot_confirm_memory` and `moot_review_tunnel` run as the trusted user for
/// sessions whose context `reviewsAsTrustedUser` on a call at `.noGrant`; under
/// a restrictive policy the user's decisions among them are refused
/// (`isFirstPartyUserDecision`). Under a frozen `posture` the inventory's
/// refused tools are refused by name (`EstatePosture.frozenRefusal`, the gate
/// `ToolDispatcher` uses), a `moot_memory_search` writes no recall trace
/// (`EstatePosture.recallOrigin`), and a read marks no surfaced trace used
/// (`AriaV2SurfacedRecallUsageLedger` marks a trace used only when live).
public actor FirstPartyProviderExecutor: FirstPartyProvider, FirstPartyProviderExecutorContextConsumer {
    struct SessionState {
        let instanceID: UUID
        let estateID: UUID
        let recallLedger = SurfacedRecallLedger()
        let cursorSession = AriaV2MemoryListCursorSession()
    }

    struct ListAuthority: AriaV2MemoryListAuthorizationAuthority {
        let state: AriaV2MemoryListAuthorizationState

        func authorizeMemoryList(estateID: UUID, authorization: AriaV2MemoryListAuthorization) async throws -> AriaV2MemoryListAuthorizationState {
            guard estateID == state.estateID,
                  authorization.callerID == state.callerID,
                  authorization.contextID == state.contextID,
                  authorization.policyVersion == state.policyVersion else {
                throw AriaV2MemoryListProductionSnapshotError.authorizationMismatch
            }
            return state
        }
    }

    var executorContext: (any FirstPartyProviderExecutorContext)?
    var sessions: [String: SessionState] = [:]
    let referenceExpansionLimits: ReferenceExpansionLimits
    let posture: EstatePosture

    /// Creates the provider with a host override, or limits loaded once from the
    /// user's settings when `referenceExpansionLimits` is nil. `posture` is the
    /// serve's posture; nil takes the environment's (`MOOTX01_FROZEN`), as
    /// `ToolDispatcher` does when its host passes none.
    public init(referenceExpansionLimits: ReferenceExpansionLimits? = nil, posture: EstatePosture? = nil) {
        self.referenceExpansionLimits = referenceExpansionLimits ?? RecallDistillation.referenceExpansionLimits(
            configurationDirectory: MootProductIdentity.Storage.configurationDirectory)
        self.posture = posture ?? EstatePosture.resolve(frozenFlag: false, environment: ProcessInfo.processInfo.environment)
    }

    public func installFirstPartyProviderExecutorContext(_ context: any FirstPartyProviderExecutorContext) async {
        executorContext = context
        // A new daemon host is a new authority boundary.  Never carry cursors
        // or surfaced-memory state across it.
        sessions.removeAll(keepingCapacity: false)
    }

    public func isFirstPartyProviderTool(_ name: String) async -> Bool {
        FirstPartyProviderCatalog.registry.operation(named: name) != nil
    }

    public var firstPartyProviderToolList: [ProjectedTool] {
        get async { FirstPartyProviderCatalog.projectedTools }
    }

    public func dispatchFirstPartyProviderTool(
        name: String,
        arguments: JSONValue,
        context call: FirstPartyProviderCallContext
    ) async throws -> JSONValue {
        let result = try await dispatchAdmitted(name: name, arguments: arguments, context: call)
        // Every refusal leaves with its meta, named by this
        // provider's contract version and catalog digest, the identity its
        // moot_help reports. The name is in the catalog (checked first in
        // dispatchAdmitted), so the effect lookup cannot miss.
        guard let effect = FirstPartyProviderCatalog.registry.operation(named: name)?.effect else { return result }
        return AriaV2Envelope.withRefusalMeta(
            result,
            buildID: FirstPartyProviderCatalog.contractVersion,
            capabilityDigest: FirstPartyProviderCatalog.capabilityDigest,
            effect: effect)
    }
}
