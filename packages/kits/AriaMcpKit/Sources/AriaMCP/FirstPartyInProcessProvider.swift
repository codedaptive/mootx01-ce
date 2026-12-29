import AriaMCPWire
import Foundation
import ServingLib

/// The estate session handed to the in-process provider's executor. It always
/// returns the one session the owner passed in: the owner's process holds the
/// estate open for as long as it holds this provider, so there is no daemon
/// close-and-reopen for the executor to refresh across.
private struct FixedEstateSessionContext: FirstPartyProviderExecutorContext {
    let session: FirstPartyProviderEstateSession

    func currentEstateSession() async throws -> FirstPartyProviderEstateSession {
        session
    }
}

/// The stable first-party provider, entered in-process by the process that
/// owns the estate.
///
/// The iOS app is the owner: it opens the estate itself (through MootBridge)
/// and there is no daemon and no authenticated HTTP wire between the app and
/// its own estate. This entry lets that process call the same stable provider
/// catalog (`FirstPartyProviderCatalog`) the daemon serves, without a
/// transport.
///
/// It is first-party by construction, not by credential: the only caller that
/// can hold an instance is code that already holds the open
/// `FirstPartyProviderEstateSession`, which is the owner's own process. The
/// call context is minted once per instance, inside this type, from the
/// session's estate; `FirstPartyProviderCallContext` has no public
/// initializer or minter, so no caller can build or widen one, and no public
/// parameter chooses or widens the recall policy. A call is
/// admitted by `FirstPartyProviderAdmission`, the same implementation the
/// daemon's `tools/call` provider branch runs: one compatibility check, one
/// per-tuple argument grammar and one recall-policy narrowing, so the two entries
/// cannot drift apart.
///
/// This is not an MCP tool. It adds nothing to `tools/list` and does not move
/// the capability digest.
public actor FirstPartyInProcessProvider {
    private let provider: any FirstPartyProvider
    private let recallPolicyAuthority: any FirstPartyRecallPolicyAuthority
    /// Minted once and reused for every call, so the executor keeps one
    /// session's cursor and surfaced-recall state for the life of this instance.
    private let ownerContext: FirstPartyProviderCallContext

    /// The stable provider's discovery record: the catalog's current contract
    /// version, supported ARIA version, capability set and digest. A caller
    /// reads it to learn the contract it will pin in `compatibility`.
    public static var discovery: FirstPartyProviderDiscovery {
        FirstPartyProviderCatalog.discovery
    }

    /// The compatibility record a caller passes to `callTool`: the three-key
    /// current tuple (`contract_version`, `aria_supported_version`,
    /// `capability_digest`).
    ///
    /// `discovery.jsonValue` is not usable here: it carries five keys
    /// (it adds `provider` and `capabilities`), and admission accepts exactly
    /// the three-key tuple.
    public static var compatibility: JSONValue {
        .object([
            "contract_version": .string(FirstPartyProviderCatalog.contractVersion),
            "aria_supported_version": .string(FirstPartyProviderCatalog.supportedARIAVersion),
            "capability_digest": .string(FirstPartyProviderCatalog.capabilityDigest),
        ])
    }

    /// Serve the stable provider against the estate the caller owns.
    ///
    /// - Parameter estateSession: the open estate. The provider's executor
    ///   answers only for this estate, and the minted owner context names it.
    ///
    /// Recall is bounded by the daemon composition's authority,
    /// `FirstPartyNoGrantRecallPolicyAuthority`: the owner's own policy, which
    /// the sensitivity unlock grant does not lift for the stable provider.
    public init(estateSession: FirstPartyProviderEstateSession) async {
        await self.init(
            estateSession: estateSession,
            provider: FirstPartyProviderExecutor(),
            recallPolicyAuthority: FirstPartyNoGrantRecallPolicyAuthority()
        )
    }

    /// Serve `provider` against `estateSession` through `recallPolicyAuthority`.
    /// Internal so tests can substitute a recording provider and a fixed
    /// authority; the public initializer fixes both to the daemon's.
    ///
    /// When `provider` consumes an executor context, it is given one that
    /// always returns `estateSession`.
    init(
        estateSession: FirstPartyProviderEstateSession,
        provider: any FirstPartyProvider,
        recallPolicyAuthority: any FirstPartyRecallPolicyAuthority
    ) async {
        self.provider = provider
        self.recallPolicyAuthority = recallPolicyAuthority
        // A random 16-byte session identifier, the width a wire session
        // carries (`FirstPartyAuthProtocol.sessionIdentifierByteCount`). A
        // UUID's 16 random bytes fill it; nothing else about the UUID matters.
        let sessionBytes = withUnsafeBytes(of: UUID().uuid) { Array($0) }
        self.ownerContext = FirstPartyProviderCallContext(
            ownerSessionIdentifier: sessionBytes,
            instanceIdentifier: UUID(),
            estateIdentifier: estateSession.handle.estateUUID
        )
        if let consumer = provider as? any FirstPartyProviderExecutorContextConsumer {
            await consumer.installFirstPartyProviderExecutorContext(
                FixedEstateSessionContext(session: estateSession)
            )
        }
    }

    /// Call one stable-provider tool as the estate's owner.
    ///
    /// - Parameters:
    ///   - name: the provider tool name.
    ///   - arguments: the tool arguments, as a `tools/call` would carry them.
    ///   - compatibility: the caller's pinned tuple, normally
    ///     `FirstPartyInProcessProvider.compatibility`. Nil, or a tuple that
    ///     does not match the catalog, is refused with `invalidParams` before
    ///     the provider is reached.
    /// - Returns: the provider's result, the same `JSONValue` the daemon would
    ///   have returned in the `tools/call` response.
    /// - Throws: `JSONRPCError` with `methodNotFound` when the provider does
    ///   not own `name`, and with the admission's `invalidParams` refusals,
    ///   exactly as the daemon path would.
    public func callTool(
        name: String,
        arguments: JSONValue,
        compatibility: JSONValue?
    ) async throws -> JSONValue {
        guard await provider.isFirstPartyProviderTool(name) else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.methodNotFound,
                message: "Method not found: \(name)"
            )
        }
        return try await FirstPartyProviderAdmission.dispatch(
            name: name,
            arguments: arguments,
            compatibility: compatibility,
            verifiedContext: ownerContext,
            provider: provider,
            recallPolicyAuthority: recallPolicyAuthority
        )
    }
}
