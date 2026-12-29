// DrawerStore+Open.swift
//
// The static helpers `init` runs at open: side declarations, the estate
// uuid classification and the v1 manifest defaults.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    static func attachSideDeclarations(storage: any Storage, fresh: Bool) async throws {
        for (declaration, createIfAbsent) in [
            (FactDerivationBindingStore.schemaDeclaration, false),
            (FactCanonicalValueStore.schemaDeclaration, false),
            (RecallRating.schema, fresh),
        ] {
            let applied = try await storage.currentSchemaVersion(for: declaration.kitID)
            if applied == declaration.version {
                try await storage.openExisting(schema: declaration)
            } else if applied == 0 && createIfAbsent {
                try await storage.open(schema: declaration)
            }
        }
    }

    /// Read the manifest `estate_uuid` value and classify it as a fresh
    /// estate (`.absent`), a valid persisted identity (`.present`), or
    /// data corruption (throws). The three outcomes are mutually
    /// exclusive and exhaustive:
    ///   • row missing / value missing / non-text → `.absent` (fresh).
    ///   • value present and parses as a UUID → `.present(uuid)`.
    ///   • value present but does NOT parse → throws
    ///     `corruptStoredValue(table: "manifest", column: "estate_uuid",
    ///     storedText:)`, fail-loud, never a fabricated default.
    static func classifyEstateUuid(
        storage: any Storage
    ) async throws -> EstateUuidState {
        let rows = try await storage.rowStore.query(
            table: "manifest",
            where: .eq(Column(table: "manifest", name: "key"), .text("estate_uuid")))
        // Absent: no row, no value, or a non-text value. A fresh, never-
        // written estate. Legitimate — derive/assign as a new estate.
        guard let v = rows.first?["value"], case let .text(s) = v else {
            return .absent
        }
        // Present: the value exists, so it MUST parse. A non-parseable
        // value is corruption — fail loud rather than mint a random UUID.
        guard let uuid = UUID(uuidString: s) else {
            throw LocusKitError.corruptStoredValue(
                table: "manifest", column: "estate_uuid", storedText: s)
        }
        return .present(uuid: uuid, rawText: s)
    }

    // MARK: - Manifest v1 defaults

    /// Populate the v1 well-known manifest keys. Queries each key and
    /// inserts it only when absent (a "do not overwrite" presence check), so
    /// the estate_uuid written on first open stays stable across
    /// every subsequent open. federation_group_id is intentionally
    /// absent (its absence means "not federated"). active_storage_mode
    /// "8" is L1 lossless page compression per the Q10a leaning.
    static func populateV1ManifestDefaults(storage: any Storage, now: Date) async throws {
        // The manifest keeps created_at / last_modified as plain text in its
        // value column, not in a declared timestamp column, so they go through
        // PersistenceKit's timestamp codec directly (`readManifest` parses them
        // back with `ISO8601.date(from:)`): one writer and one parser for every
        // timestamp text, proleptic Gregorian and clamped (PERSISTENCEKIT_SPEC I-3).
        let timestamp = ISO8601.string(from: now)
        let estateUUID = UUID().uuidString

        let defaults: [(String, String)] = [
            ("manifest_version", "1.0"),
            // The value names the estate format this binary writes. An estate
            // it builds has no `chunks` copy lane, and stores its
            // vectors in shadow generations.
            ("schema_version", "1.1"),
            ("estate_uuid", estateUUID),
            ("estate_name", ""),
            ("owner_identifier", ""),
            ("lattice_citation", "UDC:2024+Wikidata:2024-Q3"),
            ("framework_profile", "unspecified_v0"),
            ("framework_profile_definition", "{}"),
            ("zoom_window_low", "0"),
            ("zoom_window_high", "99"),
            ("access_posture", "0"),
            ("provenance_defaults", "0"),
            ("active_storage_mode", "8"),
            ("tables_present", ""),
            ("created_at", timestamp),
            ("last_modified", timestamp),
            ("bitmap_layout_version", "v1.0"),
            ("provenance_bitmap_version", "v1.0")
        ]

        for (key, value) in defaults {
            // Insert only when absent. A plain insert would throw on
            // the second open (duplicate key); a query-then-insert
            // keeps first-open values authoritative.
            let existing = try await storage.rowStore.query(
                table: "manifest",
                where: .eq(Column(table: "manifest", name: "key"), .text(key))
            )
            if existing.isEmpty {
                _ = try await storage.rowStore.insert(
                    table: "manifest",
                    values: ["key": .text(key), "value": .text(value)]
                )
            }
        }
    }
}
