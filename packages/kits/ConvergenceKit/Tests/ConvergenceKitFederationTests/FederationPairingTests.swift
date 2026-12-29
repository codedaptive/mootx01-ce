// FederationPairingTests.swift
//
// The in-process pairing suite: its declaration and the makeStorage and
// makeManifest helpers its tests share. The tests pair two
// FederationSyncEngine instances over a shared FederationRelay and live in:
// - FederationPairingTests+Replication.swift: a row written on A reaches B
//   after push and pull, and the pairing reloads from _fed_peers after
//   disable and re-enable, with no new pair() call.
// - FederationPairingTests+EnvelopeAuthentication.swift: pull rejects an
//   envelope from an unpaired sender, and one that claims a paired peer's
//   key but is signed with another key.
// - FederationPairingTests+HandshakeValidation.swift: the accepter rejects a
//   proposal signed with the wrong key, and the proposer rejects an
//   acceptance whose family does not match, registering no peer.

import Testing
import Foundation
import SubstrateTypes
import ConvergenceKit
@testable import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitInMemory
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways. See packages/libs/Substrate{Types,
// Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

@Suite("Federation in-process pairing")
struct FederationPairingTests {

    func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [
                        .uuid("id"),
                        .text("note"),
                        .bitmap("flags")
                    ],
                    primaryKey: ["id"]
                )
            ],
            indices: [],
            migrations: []
        ))
        return storage
    }

    func makeManifest() -> SyncManifest {
        SyncManifest(
            kitID: "TestKit",
            schemaVersion: 1,
            zoneIdentifier: "test-zone",
            tables: [SyncedTable(name: "items", primaryKeyColumn: "id")]
        )
    }

}
