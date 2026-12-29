// FirstPartyProviderCallContext.swift
import Foundation

/// Verified facts bound to one first-party call.  There are exactly three
/// sanctioned minters, and none decodes this from caller parameters or
/// retains it as a global session:
///
/// - `HTTPServer` builds it only after the request MAC and replay window
///   succeed (the daemon's authenticated transport);
/// - `FirstPartyInProcessProvider` builds it once for the process that owns the
///   estate, which needs no transport authentication because the caller is
///   the owner's own process;
/// - `managerSession(identity:)` builds a manager session, held at the
///   no-grant policy (R-363, S-515), only for
///   `ARIA_MCPDispatcher.managerLane(_:)`, which takes the capability
///   `FirstPartyAuthServer.managerLaneCapability()` issues.
///
/// The in-process owner session, every manager session and an authenticated
/// session not restricted to exportable recall carry the trusted-user
/// reviewer context (`reviewsAsTrustedUser`); a restricted session does not.
/// They decide as the user only on a call whose policy is `.noGrant`
/// (`reviewContext`).
///
/// Every initializer and minter is `internal`, so product composition cannot
/// manufacture a caller, and no public call mints trusted review from the
/// public identity alone.
public struct FirstPartyProviderCallContext: Sendable, Equatable {
    public let sessionIdentifier: [UInt8]
    public let sequence: UInt64
    public let instanceIdentifier: UUID
    public let estateIdentifier: UUID
    public let recallPolicy: FirstPartyRecallPolicy
    /// True for a manager session: its own `recallPolicy` is a ceiling that
    /// `narrowedRecallPolicy(by:)` never lifts. False for every other minter.
    let holdsRecallPolicy: Bool
    /// True when the session is a human-driven first-party app session, which
    /// reviews tunnels, and accepts and confirms memories, as the trusted user
    /// on a call at `.noGrant` (`reviewContext`).
    /// Set only by the minter, never from a request.
    let reviewsAsTrustedUser: Bool

    init(
        authenticated: FirstPartyAuthenticatedRequest,
        identity: FirstPartyServerIdentity,
        recallPolicy: FirstPartyRecallPolicy = .noGrant
    ) {
        self.sessionIdentifier = authenticated.sessionIdentifier
        self.sequence = authenticated.sequence
        self.instanceIdentifier = identity.instanceIdentifier
        self.estateIdentifier = identity.estateIdentifier
        self.recallPolicy = authenticated.restrictsRecallToExportable
            ? FirstPartyRecallPolicy(
                maximumSensitivity: .elevated,
                exportability: .exportableOnly
            )
            : recallPolicy
        self.holdsRecallPolicy = false
        self.reviewsAsTrustedUser = !authenticated.restrictsRecallToExportable
    }

    /// The context of the process that owns the estate, minted once by
    /// `FirstPartyInProcessProvider`.
    ///
    /// The recall policy is always `.noGrant`: the owner's own session carries
    /// no cap of its own, exactly as the daemon's unrestricted owner session
    /// does, and the shared admission then narrows it through the recall
    /// authority like any other call. No parameter can name a policy.
    ///
    /// `sequence` is the constant 0 because the in-process path has no wire
    /// and no replay window; `FirstPartyProviderExecutor` keys its state on
    /// `sessionIdentifier` and `instanceIdentifier` and never reads it.
    init(ownerSessionIdentifier: [UInt8], instanceIdentifier: UUID, estateIdentifier: UUID) {
        self.sessionIdentifier = ownerSessionIdentifier
        self.sequence = 0
        self.instanceIdentifier = instanceIdentifier
        self.estateIdentifier = estateIdentifier
        self.recallPolicy = .noGrant
        self.holdsRecallPolicy = false
        self.reviewsAsTrustedUser = true
    }

    // In the declaration's file: it calls the private `init(…holdsRecallPolicy:)`.
    /// A manager session for `identity`'s estate (R-363, S-515).
    ///
    /// Its recall policy is held at `.noGrant` (`.elevated`, any
    /// exportability) whatever unlock grant is live: a recall authority can
    /// narrow it on a call (a lower sensitivity, or exportable-only) but never
    /// raise it. No parameter can name a policy.
    ///
    /// Each call mints a fresh random 16-byte session identifier, the width a
    /// wire session carries, and `sequence` is 0 (no wire, no replay window).
    /// The provider executor's cursors and the surfaced-recall ledger are keyed
    /// per session identifier, so mootx01 holds one manager session per
    /// moot-mgr connection and reuses it for that connection's calls.
    static func managerSession(identity: FirstPartyServerIdentity) -> Self {
        Self(
            sessionIdentifier: withUnsafeBytes(of: UUID().uuid) { Array($0) },
            sequence: 0,
            instanceIdentifier: identity.instanceIdentifier,
            estateIdentifier: identity.estateIdentifier,
            recallPolicy: .noGrant,
            holdsRecallPolicy: true,
            reviewsAsTrustedUser: true
        )
    }

    func withRecallPolicy(_ recallPolicy: FirstPartyRecallPolicy) -> Self {
        Self(
            sessionIdentifier: sessionIdentifier,
            sequence: sequence,
            instanceIdentifier: instanceIdentifier,
            estateIdentifier: estateIdentifier,
            recallPolicy: recallPolicy,
            holdsRecallPolicy: holdsRecallPolicy,
            reviewsAsTrustedUser: reviewsAsTrustedUser
        )
    }

    private init(
        sessionIdentifier: [UInt8],
        sequence: UInt64,
        instanceIdentifier: UUID,
        estateIdentifier: UUID,
        recallPolicy: FirstPartyRecallPolicy,
        holdsRecallPolicy: Bool,
        reviewsAsTrustedUser: Bool
    ) {
        self.sessionIdentifier = sessionIdentifier
        self.sequence = sequence
        self.instanceIdentifier = instanceIdentifier
        self.estateIdentifier = estateIdentifier
        self.recallPolicy = recallPolicy
        self.holdsRecallPolicy = holdsRecallPolicy
        self.reviewsAsTrustedUser = reviewsAsTrustedUser
    }
}
