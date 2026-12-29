// FederationStateActor+Identity.swift
//
// FederationStateActor's persistent estate identity and paired-peer registry.

import Foundation
import MootProductIdentity
import PersistenceKit
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitFederation.Engine")

extension FederationStateActor {
    // MARK: - Persistent estate identity (I-8)

    /// Load the estate Ed25519 identity from `_fed_identity`, or mint and
    /// persist one on the estate's first `enable()`. One identity per estate
    /// (I-8), so every later `enable()` reloads the same keypair. Runs after
    /// `ensureFedSyncMetaTable` and before anything reads `localIdentity`.
    ///
    /// The 32-byte private key lives in the estate SQLite file, which SQLCipher
    /// covers at rest.
    func loadOrMintIdentity(storage: any Storage) async throws {
        let rows = try await storage.rowStore.query(
            table: Self.fedIdentityTable,
            where: .eq(
                Column(table: Self.fedIdentityTable, name: "key_id"),
                .text("local")
            )
        )
        if let row = rows.first, case .blob(let secretBlob) = row["secret_key"] {
            localIdentity = try LocalIdentity(privateKeyBytes: secretBlob)
            logger.debug("federation: restored LocalIdentity from _fed_identity")
            return
        }
        let newIdentity = LocalIdentity()
        let now = ISO8601DateFormatter().string(from: Date())
        _ = try await storage.rowStore.upsertSync(
            table: Self.fedIdentityTable,
            values: [
                "key_id":     .text("local"),
                "secret_key": .blob(newIdentity.privateKey.rawRepresentation),
                "public_key": .blob(newIdentity.publicKey),
                "created_at": .text(now),
            ],
            conflictColumns: ["key_id"]
        )
        localIdentity = newIdentity
        logger.info("federation: minted new LocalIdentity for estate, persisted to _fed_identity")
    }

    // MARK: - Paired peer persistence (_fed_peers)

    /// `peer_id` for `_fed_peers`: the first 16 bytes of the Ed25519 public
    /// key as a UUID, so re-pairing a peer upserts the same row. No hashing:
    /// an Ed25519 public key already carries enough entropy in those bytes.
    private func peerUUID(from publicKey: Data) -> String {
        let bytes = publicKey.prefix(16)
        return UUID(uuid: (
            bytes[bytes.startIndex],
            bytes[bytes.startIndex + 1],
            bytes[bytes.startIndex + 2],
            bytes[bytes.startIndex + 3],
            bytes[bytes.startIndex + 4],
            bytes[bytes.startIndex + 5],
            bytes[bytes.startIndex + 6],
            bytes[bytes.startIndex + 7],
            bytes[bytes.startIndex + 8],
            bytes[bytes.startIndex + 9],
            bytes[bytes.startIndex + 10],
            bytes[bytes.startIndex + 11],
            bytes[bytes.startIndex + 12],
            bytes[bytes.startIndex + 13],
            bytes[bytes.startIndex + 14],
            bytes[bytes.startIndex + 15]
        )).uuidString
    }

    /// Upsert a paired peer into `_fed_peers`; re-pairing the same key
    /// overwrites its row instead of adding one.
    func persistPeer(publicKey: Data, family: HyperplaneFamilySpec, storage: any Storage) async throws {
        let peerID = peerUUID(from: publicKey)
        let now = ISO8601DateFormatter().string(from: Date())
        _ = try await storage.rowStore.upsert(
            table: Self.fedPeersTable,
            values: [
                "peer_id":         .text(peerID),
                "public_key":      .blob(publicKey),
                "family_seed":     .int(Int64(bitPattern: family.seed)),
                "family_dimension": .int(Int64(family.dimension)),
                "paired_at":       .text(now),
            ],
            conflictColumns: ["peer_id"]
        )
        logger.debug("federation: persisted peer \(peerID) to _fed_peers")
    }

    /// Rebuild the in-memory `peers` from `_fed_peers`. An unreadable row is
    /// skipped with a warning; it does not fail `enable()`.
    func reloadPeers(storage: any Storage) async throws {
        let rows = try await storage.rowStore.query(table: Self.fedPeersTable)
        var loaded = 0
        for row in rows {
            guard
                case .blob(let pubKey) = row["public_key"],
                case .int(let seedInt) = row["family_seed"],
                case .int(let dimInt) = row["family_dimension"]
            else {
                logger.warning("federation: _fed_peers row with unreadable columns — skipped")
                continue
            }
            let family = HyperplaneFamilySpec(
                seed: UInt64(bitPattern: seedInt),
                dimension: Int(dimInt)
            )
            peers.append(PairedPeer(publicKey: pubKey, family: family))
            loaded += 1
        }
        if loaded > 0 {
            logger.info("federation: reloaded \(loaded) paired peer(s) from _fed_peers")
        }
    }
}
