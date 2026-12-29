// FirstPartyProviderAdmission.swift
import AriaMCPWire
import ServingLib

/// The single admission path for a stable first-party provider call.
///
/// The daemon (`ARIA_MCPDispatcher.toolsCall`) and the in-process entry
/// (`FirstPartyInProcessProvider.callTool`) both run a call through
/// `dispatch(...)`, so the two cannot drift: the same compatibility check, the
/// same per-tuple argument grammar, and the same recall-policy narrowing apply to a
/// call whichever way it arrived. The caller supplies only facts it has already
/// verified (`verifiedContext`) and the daemon-owned authority; nothing in the
/// wire arguments can choose a recall policy.
enum FirstPartyProviderAdmission {
    /// Admit one call, then hand it to `provider`.
    ///
    /// - Parameters:
    ///   - compatibility: the caller's `first_party_provider` tuple, or nil
    ///     when the caller sent none. A missing or non-matching tuple is
    ///     refused with `invalidParams` before the provider or any estate
    ///     state is touched.
    ///   - verifiedContext: the verified call facts, with the context's own
    ///     recall policy as the starting point.
    ///   - recallPolicyAuthority: narrows the context's policy for this call.
    static func dispatch(
        name: String,
        arguments: JSONValue,
        compatibility: JSONValue?,
        verifiedContext: FirstPartyProviderCallContext,
        provider: any FirstPartyProvider,
        recallPolicyAuthority: any FirstPartyRecallPolicyAuthority
    ) async throws -> JSONValue {
        // Stable provider calls pin the exact discovery tuple observed during
        // initialization. A mismatch is rejected before it reaches executor
        // state or an estate mutation.
        guard let compatibilityRecord = compatibility?.objectValue,
              let contractVersion = FirstPartyProviderCatalog.admittedContractVersion(compatibilityRecord) else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "stable FirstPartyProvider calls require a matching first_party_provider compatibility record"
            )
        }
        // Every older admitted tuple (1.2.0, 1.1.0 and 1.0.0) is paired with its
        // own argument grammar, so a client pinned to it can never reach an
        // operation or field a newer grammar added (the 1.3.0 operations are
        // refused by name and the 1.3.0 moot_fact_search filter by argument
        // for each of them; the 1.2.0 selector is refused by value for 1.1.0
        // and 1.0.0). The current tuple's grammar is enforced
        // by the provider's own executor.
        if contractVersion != FirstPartyProviderCatalog.contractVersion {
            guard let stableArguments = arguments.objectValue else {
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: "tools/call arguments must be an object"
                )
            }
            try FirstPartyProviderCatalog.validateArguments(
                name: name,
                arguments: stableArguments,
                contractVersion: contractVersion
            )
        }
        let authorityPolicy = await recallPolicyAuthority
            .currentFirstPartyRecallPolicy(for: verifiedContext)
        let context = verifiedContext.withRecallPolicy(
            verifiedContext.narrowedRecallPolicy(by: authorityPolicy)
        )
        return try await provider.dispatchFirstPartyProviderTool(
            name: name,
            arguments: arguments,
            context: context
        )
    }
}
