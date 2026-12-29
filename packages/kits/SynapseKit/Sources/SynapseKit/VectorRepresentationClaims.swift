// VectorRepresentationClaims.swift
//
// Executable representation-ownership manifest.
//
// The `vectors` table has no lane-owner field, and GLK and CorpusKit
// already use overlapping model IDs — so "same model ID" is NOT proof of
// ownership, and a Drawer-keyed vector may be a shared representation
// consumed by several lanes. This ledger records, per REPRESENTATION KEY
// (modelID, modelVersion, vectorIndex), which consumers produced or
// consume that representation:
//
//   - a representation with one claimant is EXCLUSIVE to that consumer:
//     the consumer may delete its rows by exact key;
//   - a representation with several claimants is SHARED: deleting one
//     consumer's index releases that consumer's claim only, and a vector
//     row may be deleted only when no retained lane still claims the
//     representation.
//
// This is deliberately a CONSUMER LEDGER, not a payload copy, not a
// lane-specific ID scheme, and not a model-ID naming convention: claims
// are explicit rows a lifecycle path must write and release.

import Foundation
import PersistenceKit

/// Durable consumer-claims ledger over vector representations.
public actor VectorRepresentationClaims {

    /// The kit id this ledger's schema-version row is keyed by. The single
    /// source for `schemaDeclaration.kitID`; `formerKitIDs` lists the ids
    /// that row carried under earlier names of the kit.
    public static let kitID = "SynapseKitClaims"

    public static let formerKitIDs: [String] = ["VectorKitClaims"]

    public static func prepareSchemaLedger(storage: any Storage) async throws {
        try await SchemaLedgerPreparation.moveFormerRows(
            on: storage, from: formerKitIDs, to: kitID)
    }

    public static let schemaDeclaration = SchemaDeclaration(
        kitID: kitID,
        version: 1,
        tables: [
            TableDeclaration(
                name: "vector_rep_claims",
                columns: [
                    .text("model_id", nullable: false),
                    .text("model_version", nullable: false),
                    .int("vector_index", nullable: false),
                    // The claiming lane, e.g. "corpus" or "glk-encode".
                    // Free-form but stable per consumer.
                    .text("consumer", nullable: false),
                    .timestamp("claimed_at", nullable: false)
                ],
                primaryKey: ["model_id", "model_version", "vector_index", "consumer"]
            )
        ],
        indices: [
            IndexDeclaration(
                name: "idx_vector_rep_claims_consumer",
                table: "vector_rep_claims",
                columns: ["consumer"]
            )
        ]
    )

    let storage: any Storage
    let shadowAdmission: ShadowMutationAdmission?

    public init(storage: any Storage) {
        self.storage = storage
        self.shadowAdmission = ShadowMutationAdmission.shared(for: storage)
    }
}
