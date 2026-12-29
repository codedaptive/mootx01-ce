// ARIA_MCPDispatcher.swift
//
// Over 150 lines on purpose. Both initializers and the lane builders
// `managerLane` and `publicLane` write the five `private(set)` properties.
// Swift lets only code in this file use those setters, an initializer in an
// extension in another file included, so all five stay here. The other
// methods are in the `ARIA_MCPDispatcher+<Concern>.swift` extensions.
import AriaMCPWire
import GeniusLocusKit

/// The method router. Owns the tool registry and the estate
/// dispatcher, calls each on the right inbound method, and converts
/// thrown JSON-RPC errors into response payloads.
public struct ARIA_MCPDispatcher: Sendable {
    public let info: ServerInfo
    /// The effective tool list for tools/list.
    ///
    /// In the full (GLK-backed) dispatcher this is `ToolProjection.tools()`. In
    /// community-only mode it is `communityHandler.communityToolList`. On the HTTP
    /// plain lane (returned by `publicLane`) community tools are stripped so they
    /// do not appear in the third-party client's tool list — `publicLane` filters
    /// this array when it nils out the community handler.
    ///
    /// `private(set)` so `publicLane` can adjust the list without exposing a
    /// general mutation surface. Callers read the list; they never write it.
    public private(set) var tools: [ProjectedTool]
    /// The GeniusLocusKit-backed dispatcher. Optional to support community-only mode
    /// where only `moot_community_*` tools are served and no GeniusLocusKit
    /// actor is available. When nil, non-community tool calls return methodNotFound.
    public let tooling: ToolDispatcher?
    /// Community-contract tool handler, or nil.
    ///
    /// When set, community tools are routed here BEFORE falling through to `tooling`.
    /// Defined as an existential so MootCommunityDaemon can inject its conformer
    /// without a circular dependency.
    ///
    /// On the HTTP plain (third-party) lane this is nil — `publicLane` strips it so
    /// the plain lane behaves as if no community handler exists. Direct dispatcher
    /// callers (unit tests, community-only mode via `(info:communityHandler:)`) are
    /// unaffected; they never call `publicLane`.
    ///
    /// `private(set)` so `publicLane` can nil it without exposing a general mutation
    /// surface. Callers read the handler; they never write it.
    public private(set) var communityHandler: (any CommunityToolHandler)?

    /// Dynamic product-tool surface. Nil on the ordinary HTTP lane.
    public private(set) var firstPartyHandler: (any FirstPartyToolHandler)?

    /// Fixed provider surface for authenticated native callers. It is separate
    /// from the selected public catalog and is stripped from the HTTP public
    /// lane with the verified caller context.
    public private(set) var firstPartyProvider: (any FirstPartyProvider)?

    /// The estate's foreground gate a tools/call holds; nil on a lane with no estate gate.
    public private(set) var foregroundGate: ForegroundGate?

    /// The authenticated first-party identity this dispatcher reports, or `nil`
    /// on the ordinary third-party lane.
    ///
    /// **This is NOT a configuration knob and must never be set by a caller.**
    /// It is `internal(set)` and is populated in two places:
    /// `HTTPServer.firstPartyDispatch`, from the live `FirstPartyAuthServer`'s own
    /// identity, for the duration of one authenticated dispatch; and
    /// `managerLane(_:foregroundGate:)`, which builds a manager lane's copy from its
    /// capability's identity.
    ///
    /// Deriving it from the authenticator, rather than taking it as an
    /// independent initializer parameter, keeps the two from diverging:
    /// `HTTPServer` hands the SAME dispatcher to both lanes, so a free-standing
    /// identity would make the UNAUTHENTICATED public lane advertise
    /// `authenticated-first-party` and publish the daemon's instance and estate
    /// identifiers, and leaving it unset would make the authenticated lane fail
    /// to report them.
    public internal(set) var firstPartyIdentity: FirstPartyServerIdentity?

    /// Verified per-request facts. This is populated only by the authenticated
    /// HTTP router and by `managerLane(_:foregroundGate:)` (a manager session), and is
    /// never decoded from a tool argument.
    var firstPartyProviderCallContext: FirstPartyProviderCallContext?

    /// Daemon authority resolved after transport verification, before a stable
    /// provider call. It cannot be selected by an MCP client. The default is
    /// `FirstPartyNoGrantRecallPolicyAuthority`: the stable provider is not
    /// lifted by the sensitivity unlock grant (its executor closes aggregate
    /// reads under any policy other than `.noGrant`), so the grant reaches only
    /// the Community path.
    let firstPartyRecallPolicyAuthority: any FirstPartyRecallPolicyAuthority

    /// Daemon authority resolved after transport verification, before a
    /// Community call. It cannot be selected by an MCP client. Unless a
    /// composition supplies one, it is the live unlock grant in
    /// `sensitivityUnlockLedger` (`FirstPartyUnlockGrantRecallPolicyAuthority`):
    /// the owner session reviews up to the grant, a restricted session and a
    /// manager session stay at their caps
    /// (`FirstPartyProviderCallContext.narrowedRecallPolicy(by:)`).
    let communityRecallPolicyAuthority: any FirstPartyRecallPolicyAuthority

    /// The daemon's sensitivity unlock grant: the ledger `POST
    /// /api/control/unlock` writes, `POST /api/control/lock` clears and `GET
    /// /api/control/grants` reads (`HTTPServer`). In full mode it is the
    /// `ToolDispatcher`'s own ledger, so recall and the control endpoints see one
    /// grant. In community-only mode the dispatcher owns it, created locked with
    /// the dispatcher and held for the process; value copies of the dispatcher
    /// (`publicLane`, `withVerifiedFirstPartyRequest`, `managerLane`) share the one actor, so
    /// the grant the control endpoint writes is the grant the next verified
    /// Community call reads. RAM only: a restart is locked.
    let sensitivityUnlockLedger: SensitivityGrantLedger

    /// Full-mode initializer: GeniusLocusKit-backed dispatcher, no community handler.
    /// This is the production path; the `tooling` parameter is non-optional here.
    ///
    /// The control endpoints act on `tooling`'s ledger. Full mode serves no
    /// Community surface, so its Community authority (the grant over that
    /// ledger) is never consulted.
    public init(
        info: ServerInfo,
        tooling: ToolDispatcher,
        firstPartyRecallPolicyAuthority: any FirstPartyRecallPolicyAuthority = FirstPartyNoGrantRecallPolicyAuthority()
    ) {
        self.info = info
        self.tools = ToolProjection.tools()
        self.tooling = tooling
        self.communityHandler = nil
        self.firstPartyHandler = nil
        self.firstPartyProvider = nil
        self.foregroundGate = tooling.kit.foregroundGate
        self.firstPartyIdentity = nil
        self.firstPartyProviderCallContext = nil
        self.sensitivityUnlockLedger = tooling.sensitivityUnlockLedger
        self.firstPartyRecallPolicyAuthority = firstPartyRecallPolicyAuthority
        self.communityRecallPolicyAuthority = Self.unlockGrantAuthority(tooling.sensitivityUnlockLedger)
    }

    /// Community-only initializer: no GeniusLocusKit actor required.
    /// Community tools become reachable only when the first-party HTTP router
    /// attaches a verified request, or through `managerLane(_:foregroundGate:)`. A
    /// direct instance still advertises no tools.
    ///
    /// The dispatcher owns a fresh, locked unlock grant ledger.
    /// `communityRecallPolicyAuthority` nil (the default, and what the
    /// community daemon composes) reads the live grant in it, so an owner
    /// session reviews up to `mootx01 unlock`'s grant and back at `.elevated`
    /// when it expires or is locked. Tests pass an authority over a fixture
    /// ledger and clock. `firstPartyRecallPolicyAuthority` governs stable
    /// provider calls only.
    public init(
        info: ServerInfo,
        communityHandler: any CommunityToolHandler,
        firstPartyHandler: (any FirstPartyToolHandler)? = nil,
        firstPartyProvider: (any FirstPartyProvider)? = nil,
        firstPartyRecallPolicyAuthority: any FirstPartyRecallPolicyAuthority = FirstPartyNoGrantRecallPolicyAuthority(),
        communityRecallPolicyAuthority: (any FirstPartyRecallPolicyAuthority)? = nil
    ) {
        let ledger = SensitivityGrantLedger()
        self.info = info
        self.tools = []
        self.tooling = nil
        self.communityHandler = communityHandler
        self.firstPartyHandler = firstPartyHandler
        self.firstPartyProvider = firstPartyProvider
        self.foregroundGate = nil
        self.firstPartyIdentity = nil
        self.firstPartyProviderCallContext = nil
        self.sensitivityUnlockLedger = ledger
        self.firstPartyRecallPolicyAuthority = firstPartyRecallPolicyAuthority
        self.communityRecallPolicyAuthority = communityRecallPolicyAuthority
            ?? Self.unlockGrantAuthority(ledger)
    }

    /// This dispatcher as a manager lane for the capability's estate.
    ///
    /// It takes a `FirstPartyManagerLaneCapability`, not an identity, so no
    /// public call mints trusted review from the public identity alone:
    /// outside the module's own tests, only an authenticator issues the capability
    /// (`FirstPartyAuthServer.managerLaneCapability()`), once, and only when
    /// its installation root reads, the same bar as the authenticated
    /// first-party lane.
    ///
    /// It carries the capability's identity and a fresh
    /// `FirstPartyProviderCallContext.managerSession(identity:)`, so `handle`
    /// serves ping, Community tool calls and stable provider calls through the
    /// same admission and authorities as the authenticated first-party lane,
    /// with recall held at the no-grant policy whatever unlock grant is live.
    /// `firstPartyHandler` is stripped: the product-tool surface is not
    /// reachable through a manager lane. It takes no context, so a context
    /// captured elsewhere cannot be replayed into it.
    ///
    /// Each call mints a new session. The provider executor's cursors and the
    /// surfaced-recall ledger are keyed per session identifier. An
    /// authenticator issues its capability once (a second
    /// `managerLaneCapability()` throws `.alreadyIssued`), so the mootx01
    /// daemon builds one manager lane from it for the daemon run.
    ///
    /// The lane holds `foregroundGate` for each tools/call (moot_dream excepted).
    public func managerLane(
        _ capability: FirstPartyManagerLaneCapability, foregroundGate: ForegroundGate
    ) -> ARIA_MCPDispatcher {
        var copy = self
        copy.foregroundGate = foregroundGate
        copy.firstPartyIdentity = capability.identity
        copy.firstPartyProviderCallContext = .managerSession(identity: capability.identity)
        copy.firstPartyHandler = nil
        return copy
    }

    /// This dispatcher as the HTTP plain (third-party) lane sees it.
    ///
    /// A direct community-only dispatcher also has no protected surface until
    /// the internal first-party router attaches a verified request or
    /// `managerLane(_:foregroundGate:)` attaches a manager session. `publicLane`
    /// is called only from `HTTPServer.serve` for the plain HTTP lane.
    ///
    /// Cheap: `ARIA_MCPDispatcher` is a value type; the copy is stack-allocated.
    var publicLane: ARIA_MCPDispatcher {
        var copy = self
        copy.firstPartyIdentity = nil
        copy.firstPartyProviderCallContext = nil
        // Strip community tools from the plain lane.  The tools array is
        // filtered rather than set to empty so non-community GLK tools remain
        // visible on the plain lane. In community-only mode (tooling == nil) all
        // tools have the "moot_community_" prefix, so this produces an empty list
        // — correct: no tools are advertised to unauthenticated third-party clients.
        if copy.communityHandler != nil {
            copy.communityHandler = nil
            copy.tools = copy.tools.filter { !$0.name.hasPrefix("moot_community_") }
        }
        copy.firstPartyHandler = nil
        copy.firstPartyProvider = nil
        return copy
    }
}
