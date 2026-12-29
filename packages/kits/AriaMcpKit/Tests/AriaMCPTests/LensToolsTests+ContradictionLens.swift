// LensToolsTests+ContradictionLens.swift: the contradiction lens and its secret-source and secret-endpoint redaction.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension LensToolsTests {

    // MARK: - Genuine contradiction lens

    /// `moot_lens_contradiction` returns structured `contradictsTunnels`/
    /// `conflictingFacts` arrays (AriaV2LensLower.swift case
    /// `.lensContradiction`) distinguishing the contradicts-tunnel signal
    /// from the conflicting-facts signal. With no tunnels or conflicting
    /// facts in a fresh estate, both arrays must be empty.
    @Test func contradictionLensOnEmptyEstateReturnsNone() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ctrd-1"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let result = try await dispatcher.dispatch(
            name: "moot_lens_contradiction",
            arguments: .object([:]))

        let body = try data(result)
        #expect(body["contradictsTunnels"]?.arrayValue?.isEmpty == true)
        #expect(body["conflictingFacts"]?.arrayValue?.isEmpty == true)
    }

    /// The contradiction lens must redact a fact's SOURCE drawer id when that source
    /// is Restricted/Secret, even though the emitted (Normal) facts pass the fact
    /// ceiling (guards against MCP fact tools leaking restricted/secret KG data).
    ///
    /// The facts are admitted under an explicit secret grant, then the lens is
    /// called from a fresh ungranted dispatcher.  This exercises the public
    /// write and read paths without manufacturing an inaccessible fact row.
    @Test
    func contradictionLensHidesSecretFactSource() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ctrd-redact"))
        let writer = ToolDispatcher(kit: kit, handle: handle)
        // A Secret source drawer; two conflicting Normal facts cite it.
        let secret = try await captureWithSensitivity(
            kit, handle, content: "secret provenance drawer",
            room: "policy-gate/secret-source", sensitivity: .secret)
        await writer.sensitivityUnlockLedger.grantSecret(now: Date())
        for object in ["green", "red"] {
            let filed = try await writer.dispatch(
                name: "moot_file_fact",
                arguments: .object([
                    "subject": .string("Project Aardvark"),
                    "predicate": .string("status"),
                    "object": .string(object),
                    "source_memory_id": .string(secret.id),
                ]))
            #expect(filed.objectValue?["isError"]?.boolValue == false)
        }
        let reader = ToolDispatcher(kit: kit, handle: handle)
        let result = try await reader.dispatch(
            name: "moot_lens_contradiction", arguments: .object([:]))
        let body = try text(result)
        // Facts inherit their source drawer's sensitivity, so a fact drawn from
        // a Secret drawer is itself Secret and is dropped by the lens's
        // disclosure ceiling before rendering. Withholding the fact outright is
        // strictly stronger than masking its source= token.
        #expect(!body.contains("Project Aardvark"),
                "facts derived from a Secret drawer must be withheld; got: \(body)")
        #expect(!body.contains(secret.id),
                "secret source drawer id must not leak; got: \(body)")
    }

    /// A contradicts tunnel can be created under a secret grant, but an
    /// ungranted contradiction-lens call must not disclose its secret endpoint.
    @Test
    func contradictionLensHidesSecretTunnelEndpoint() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "ctrd-secret-tunnel"))
        let writer = ToolDispatcher(kit: kit, handle: handle)
        let normal = try await captureWithSensitivity(
            kit, handle, content: "normal contradiction endpoint",
            room: "policy-gate/normal-endpoint", sensitivity: .normal)
        let secret = try await captureWithSensitivity(
            kit, handle, content: "secret contradiction endpoint",
            room: "policy-gate/secret-endpoint", sensitivity: .secret)
        await writer.sensitivityUnlockLedger.grantSecret(now: Date())
        let linked = try await writer.dispatch(
            name: "moot_link_memories",
            arguments: .object([
                "from_id": .string(normal.id),
                "to_id": .string(secret.id),
                "relationship": .string("contradicts"),
            ]))
        #expect(linked.objectValue?["isError"]?.boolValue == false)

        let reader = ToolDispatcher(kit: kit, handle: handle)
        let result = try await reader.dispatch(
            name: "moot_lens_contradiction", arguments: .object([:]))
        let body = try text(result)
        #expect(!body.contains(secret.id),
                "a secret contradiction endpoint must not leak; got: \(body)")
    }
}
