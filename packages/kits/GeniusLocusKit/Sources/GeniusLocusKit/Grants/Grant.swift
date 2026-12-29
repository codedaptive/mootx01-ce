import Foundation
import PersistenceKit

/// A grant is the unit of sharing in the federation model.
///
/// Per federation disclosure controls, a grant is an
/// explicit, signed, audited row naming the grantee, the scope
/// granularity, the content level, the lifetime, the custody mode, the
/// re-share permission, and the remaining inference budget. The row is
/// signed by the issuing estate's Ed25519 identity key (§8 of the
/// ConvergenceKit design decision) so a recipient can verify provenance
/// without contacting the issuer.
public struct Grant: Sendable, Codable, Equatable {

    /// Stable identifier for this grant.
    public let id: UUID

    /// The paired estate this grant is issued to.
    public let granteeEstateID: UUID

    /// What the grant exposes — whole estate down to a single row.
    public let scope: GrantScope

    /// Content-axis position the grant exposes, per §4.1. A plain Int
    /// rather than a typed enum because the content axis is an open
    /// ordinal the federation layer does not interpret here.
    public let contentLevel: Int

    /// How long the grant lives. See `GrantLifetime`.
    public let lifetime: GrantLifetime

    /// Which custody mode governs the scope key. See `CustodyMode`.
    public let custodyMode: CustodyMode

    /// Whether the grantee may re-share, and under what audit.
    public let reSharePermission: ReSharePermission

    /// Remaining inference budget for the grantee, per §6. A fraction
    /// in [0, 1]; the federation layer debits it as inference is spent.
    public let inferenceRemainingBudget: Double

    /// When the grant was issued. Passed in from the verb's `now`
    /// parameter so issuance is deterministic and testable.
    public let issuedAt: Date

    /// Ed25519 signature over `signingPayload`, produced by the issuing
    /// estate's identity key.
    public let signature: Data

    public init(
        id: UUID,
        granteeEstateID: UUID,
        scope: GrantScope,
        contentLevel: Int,
        lifetime: GrantLifetime,
        custodyMode: CustodyMode,
        reSharePermission: ReSharePermission,
        inferenceRemainingBudget: Double,
        issuedAt: Date,
        signature: Data
    ) {
        self.id = id
        self.granteeEstateID = granteeEstateID
        self.scope = scope
        self.contentLevel = contentLevel
        self.lifetime = lifetime
        self.custodyMode = custodyMode
        self.reSharePermission = reSharePermission
        self.inferenceRemainingBudget = inferenceRemainingBudget
        self.issuedAt = issuedAt
        self.signature = signature
    }

    /// The exact bytes the issuing estate signs and a recipient
    /// verifies. Built deterministically from every grant field except
    /// the signature itself, so the same grant always produces the same
    /// payload on any platform. A pipe-delimited canonical string
    /// (UTF-8) is used rather than `JSONEncoder` so the encoding is
    /// non-throwing and free of key-ordering ambiguity; the signature
    /// covers identity, grantee, scope, content level, lifetime,
    /// custody mode, re-share permission, budget, and issue time.
    public var signingPayload: Data {
        Self.canonicalPayload(
            id: id,
            granteeEstateID: granteeEstateID,
            scope: scope,
            contentLevel: contentLevel,
            lifetime: lifetime,
            custodyMode: custodyMode,
            reSharePermission: reSharePermission,
            inferenceRemainingBudget: inferenceRemainingBudget,
            issuedAt: issuedAt
        )
    }

    /// The instant the grant store keeps for `date` in its timestamp columns
    /// (`issued_at`, `decay_started_at`): the whole millisecond the shared
    /// timestamp codec writes, read back through the codec
    /// (`ISO8601.date(from:)` over `ISO8601.string(from:)`, PERSISTENCEKIT_SPEC
    /// I-3), which is what the SQLite and InMemory backends return. A grant is
    /// issued with its instants at this value, so the signature covers what a
    /// store round trip returns and the grant verifies after it is read
    /// back. The PostgreSQL backend decodes TIMESTAMPTZ through PostgresNIO,
    /// which can differ in the last bit for some instants (GENIUSLOCUSKIT_SPEC
    /// I-9c, known gap). The codec always reads its own canonical text, so the
    /// fallback to `date` is never taken.
    public static func storedInstant(_ date: Date) -> Date {
        ISO8601.date(from: ISO8601.string(from: date)) ?? date
    }

    /// Canonical signing bytes for the supplied field set. Shared by the
    /// `signingPayload` accessor and the issue path so issuance and
    /// verification encode identically.
    static func canonicalPayload(
        id: UUID,
        granteeEstateID: UUID,
        scope: GrantScope,
        contentLevel: Int,
        lifetime: GrantLifetime,
        custodyMode: CustodyMode,
        reSharePermission: ReSharePermission,
        inferenceRemainingBudget: Double,
        issuedAt: Date
    ) -> Data {
        // `issuedAt` is rendered as fractional seconds since the
        // reference date: a fixed numeric form independent of locale,
        // calendar, and time zone, so the bytes are identical wherever
        // they are produced or verified.
        let fields: [String] = [
            "grant-v1",
            id.uuidString,
            granteeEstateID.uuidString,
            scope.signingToken,
            String(contentLevel),
            lifetime.signingToken,
            custodyMode.signingToken,
            reSharePermission.signingToken,
            String(inferenceRemainingBudget),
            String(issuedAt.timeIntervalSinceReferenceDate)
        ]
        return Data(fields.joined(separator: "|").utf8)
    }
}
