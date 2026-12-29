import Testing
import Foundation
import CryptoKit
import PersistenceKit
@testable import GeniusLocusKit

/// Grant signing-token vectors (R-22), shared with the Rust suite
/// (`rust/tests/grant_signing_token_vectors.rs`) through
/// `Tests/Fixtures/grant_signing_tokens.json`.
///
/// The signing token is the cross-port contract: it carries `issuedAt`, the
/// `until:` instant and the decay `start:` as reference-date seconds. Each
/// case's instants are ISO-8601 text read through `ISO8601.date(from:)`, the
/// codec the grant store reads with, so a stored grant's path to verification
/// is the one tested.
///
/// Per case: the Swift payload equals the fixture payload; the Rust-made and
/// the Swift-made fixture signatures verify over the Swift payload; and a fresh
/// Swift signature over the Swift payload verifies over the fixture payload
/// (CryptoKit's Ed25519 signatures are randomized, so the bytes are not pinned).
@Suite("Grant signing-token vectors (R-22)")
struct GrantSigningTokenVectorTests {

    struct Fixture: Decodable {
        let id: String
        let grantee_estate_id: String
        let seed_hex: String
        let public_key_hex: String
        let cases: [Case]
    }

    struct Case: Decodable {
        struct Scope: Decodable { let kind: String; let value: String? }
        struct Lifetime: Decodable { let kind: String; let at: String?; let seconds: Int? }
        struct Custody: Decodable {
            let kind: String
            let half_life_seconds: Int?
            let started_at: String?
            let floor: Int?
        }
        let name: String
        let scope: Scope
        let content_level: Int
        let lifetime: Lifetime
        let custody: Custody
        let re_share: String
        let budget: Double
        let issued_at: String
        let payload: String
        let swift_signature_hex: String
        let rust_signature_hex: String
    }

    static func load() throws -> Fixture {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/grant_signing_tokens.json")
        return try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
    }

    static func unhex(_ s: String) -> Data {
        var data = Data()
        var index = s.startIndex
        while index < s.endIndex {
            let next = s.index(index, offsetBy: 2)
            data.append(UInt8(s[index..<next], radix: 16)!)
            index = next
        }
        return data
    }

    static func date(_ iso: String) throws -> Date {
        try #require(ISO8601.date(from: iso), "fixture instant \(iso) parses")
    }

    static func payload(_ fixture: Fixture, _ c: Case) throws -> Data {
        let scope: GrantScope
        switch c.scope.kind {
        case "wholeEstate": scope = .wholeEstate
        case "wing": scope = .wing(try #require(c.scope.value))
        case "room": scope = .room(try #require(c.scope.value))
        case "lattice": scope = .latticeSubtree(udcCode: try #require(c.scope.value))
        case "row":
            let rowID = try #require(c.scope.value)
            scope = .singleRow(try #require(UUID(uuidString: rowID)))
        default: throw FixtureError.unknown("scope \(c.scope.kind)")
        }
        let lifetime: GrantLifetime
        switch c.lifetime.kind {
        case "permanent": lifetime = .permanent
        case "until": lifetime = .until(try date(try #require(c.lifetime.at)))
        case "decayWindow": lifetime = .decayWindow(seconds: try #require(c.lifetime.seconds))
        default: throw FixtureError.unknown("lifetime \(c.lifetime.kind)")
        }
        let custody: CustodyMode
        switch c.custody.kind {
        case "mediated": custody = .mediated
        case "handedOver": custody = .handedOver
        // Mode 3's parameters are not in the signing token; any values do.
        case "decayDerived":
            custody = .decayDerived(threshold: 3, totalShares: 5, driftRatePerDay: .moderate,
                                    experimentalIPClearanceConfirmed: true)
        case "timeAging":
            custody = .timeAging(DecayPolicy(
                halfLifeSeconds: try #require(c.custody.half_life_seconds),
                startedAt: try date(try #require(c.custody.started_at)),
                floor: try #require(c.custody.floor)))
        default: throw FixtureError.unknown("custody \(c.custody.kind)")
        }
        let reShare: ReSharePermission
        switch c.re_share {
        case "none": reShare = .none
        case "withAudit": reShare = .withAudit
        case "free": reShare = .free
        default: throw FixtureError.unknown("re-share \(c.re_share)")
        }
        return Grant.canonicalPayload(
            id: try #require(UUID(uuidString: fixture.id)),
            granteeEstateID: try #require(UUID(uuidString: fixture.grantee_estate_id)),
            scope: scope,
            contentLevel: c.content_level,
            lifetime: lifetime,
            custodyMode: custody,
            reSharePermission: reShare,
            inferenceRemainingBudget: c.budget,
            issuedAt: try date(c.issued_at))
    }

    enum FixtureError: Error { case unknown(String) }

    @Test("grant signing-token vectors: Swift payloads match the shared vectors")
    func grantSigningTokenVectorsPayloadsMatch() throws {
        let fixture = try Self.load()
        for c in fixture.cases {
            let payload = try Self.payload(fixture, c)
            #expect(String(decoding: payload, as: UTF8.self) == c.payload,
                    "case \(c.name): Swift signing payload must equal the shared vector")
        }
    }

    @Test("grant signing-token vectors: both ports' signatures verify over the Swift payload")
    func grantSigningTokenVectorsCrossPortSignaturesVerify() throws {
        let fixture = try Self.load()
        let publicKey = try Curve25519.Signing.PublicKey(rawRepresentation: Self.unhex(fixture.public_key_hex))
        for c in fixture.cases {
            let payload = try Self.payload(fixture, c)
            #expect(publicKey.isValidSignature(Self.unhex(c.rust_signature_hex), for: payload),
                    "case \(c.name): the Rust-made signature must verify over the Swift payload")
            #expect(publicKey.isValidSignature(Self.unhex(c.swift_signature_hex), for: payload),
                    "case \(c.name): the Swift-made signature must verify over the Swift payload")
        }
    }

    @Test("grant signing-token vectors: a Swift signature verifies over the vector payload")
    func grantSigningTokenVectorsOwnSignatureVerifies() throws {
        let fixture = try Self.load()
        let key = try Curve25519.Signing.PrivateKey(rawRepresentation: Self.unhex(fixture.seed_hex))
        #expect(key.publicKey.rawRepresentation == Self.unhex(fixture.public_key_hex),
                "fixture public key derives from the seed")
        for c in fixture.cases {
            let signature = try key.signature(for: try Self.payload(fixture, c))
            #expect(key.publicKey.isValidSignature(signature, for: Data(c.payload.utf8)),
                    "case \(c.name): a Swift signature must verify over the vector payload")
        }
    }
}
