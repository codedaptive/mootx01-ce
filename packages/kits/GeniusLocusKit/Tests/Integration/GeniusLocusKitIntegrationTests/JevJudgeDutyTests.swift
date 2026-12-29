// JevJudgeDutyTests.swift
//
// The Jev judge's two GeniusLocusKit seams, from drawer bits and through the
// real fact duty:
//
//   gate input — `FactQualificationWorkflow.sourceAccess` reads the drawer's
//                adjective sensitivity (bits 6-11), exportability (12-17),
//                capture-time sensitivity (provenance bits 30-35) and vault
//                class (operational bit 30): public with normal or elevated in
//                both sensitivity fields may leave; private, restricted,
//                secret, a raw value between the tiers in either field, a
//                source captured secret and relabelled normal, and a
//                vault-class source may not. Bit 18 (the reserved locked zone)
//                is not read.
//   duty       — each source's request carries its drawer's posture; a
//                candidate the extractor reports as Jev-decided is stored with
//                KGFact bit 16 set and its confidence band, a local one without;
//                a public source as vault import captures it never reaches the
//                Jev stub, and neither does an unmarked one that matches the
//                vault-import rule (ruling R1 A): one imported before the
//                upgrade step ran, a row synced from an older peer (through the
//                LocusKit inbound seam, which marks it, and through a path
//                without it, as every Rust sync path is today) and a
//                PostgreSQL-shaped row (bitmaps read back as int).
//
// Rust twin: rust/tests/jev_judge_duty_tests.rs and the `source_access` unit
// test in fact_qualification_workflow.rs.

import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit

@Suite("Jev judge seams in the fact duty", .serialized)
struct JevJudgeDutyTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    /// A drawer with the given raw fields.
    private func drawer(sensitivity: Int64, exportability: Int64, provenanceSensitivity: Int64,
                        operational: Int64 = 0, addedBy: String = "test") -> Drawer {
        Drawer(content: "x", parentNodeId: "room", addedBy: addedBy, filedAt: now, embeddingModelID: "e",
               provenance: provenanceSensitivity << 30,
               adjectiveBitmap: (sensitivity << 6) | (exportability << 12),
               operationalBitmap: operational)
    }

    @Test("the gate's input is read from every sensitivity field the drawer carries")
    func gateInputFromDrawerBits() {
        let allowed: [(Int64, Int64)] = [(0, 0), (16, 0), (0, 16), (16, 16)]
        for (adjective, provenance) in allowed {
            let access = FactQualificationWorkflow.sourceAccess(
                drawer(sensitivity: adjective, exportability: 32, provenanceSensitivity: provenance))
            #expect(access == FactSourceAccess(sensitivity: Int(adjective), exportability: 32,
                                               provenanceSensitivity: Int(provenance), vaultClass: false))
            #expect(access.permitsLeavingDevice, "\(adjective) / \(provenance)")
        }
        let refused = [
            drawer(sensitivity: 0, exportability: 0, provenanceSensitivity: 0),       // private (the default)
            drawer(sensitivity: 32, exportability: 32, provenanceSensitivity: 0),     // restricted
            drawer(sensitivity: 48, exportability: 32, provenanceSensitivity: 0),     // secret
            drawer(sensitivity: 8, exportability: 32, provenanceSensitivity: 0),      // between tiers
            drawer(sensitivity: 0, exportability: 32, provenanceSensitivity: 48),     // captured secret, relabelled
            drawer(sensitivity: 0, exportability: 32, provenanceSensitivity: 32),     // captured restricted
            drawer(sensitivity: 0, exportability: 32, provenanceSensitivity: 8),      // capture value between tiers
            drawer(sensitivity: 0, exportability: 32, provenanceSensitivity: 0,
                   operational: DrawerFeatureFlags.isVaultClass.rawValue),            // vault-class
        ]
        for item in refused {
            #expect(!FactQualificationWorkflow.sourceAccess(item).permitsLeavingDevice, "\(item.adjectiveBitmap) \(item.provenance)")
        }
        // The vault-class leg reads bit 30; bit 18 (the reserved locked zone)
        // carries no sensitivity meaning.
        let locked = FactQualificationWorkflow.sourceAccess(drawer(sensitivity: 0, exportability: 32, provenanceSensitivity: 0,
                                                                   operational: DrawerFeatureFlags.isLockedZone.rawValue))
        #expect(!locked.vaultClass && locked.permitsLeavingDevice)
        // The vault-import rule (ruling R1 A): an unmarked drawer captured on
        // channel importedFile by any actor but the JSON or palace importer is
        // vault-class; the two importers' drawers are not.
        let imported = Int64(CaptureChannel.importedFile.rawValue)
        let unmarked = FactQualificationWorkflow.sourceAccess(
            drawer(sensitivity: 0, exportability: 32, provenanceSensitivity: 0, operational: imported))
        #expect(unmarked.vaultClass && !unmarked.permitsLeavingDevice, "an unmarked vault drawer is refused")
        for actor in VaultImportRule.otherImporters {
            let access = FactQualificationWorkflow.sourceAccess(
                drawer(sensitivity: 0, exportability: 32, provenanceSensitivity: 0, operational: imported, addedBy: actor))
            #expect(!access.vaultClass && access.permitsLeavingDevice, "\(actor)")
        }
    }

    @Test("each source's request carries its posture; a Jev-decided fact is stored with bit 16 and its confidence")
    func dutyCarriesPostureAndStoresTheJudgeBit() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: "jev-duty")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let handle = try await kit.open(storage: storage, owner: credentials, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        func capture(_ text: String, exportability: AdjectiveExportability,
                     provenanceSensitivity: Sensitivity = .normal) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(content: text, channel: .typed, room: "facts",
                latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1",
                provenanceSensitivity: provenanceSensitivity, eventTime: now, exportability: exportability), now: now)
        }
        let open = try await capture("Zoë's birthday is June 20.", exportability: .public_)
        let closed = try await capture("Ada's birthday is June 20.", exportability: .private_)
        let relabelled = try await capture("Bo's birthday is June 20.", exportability: .public_, provenanceSensitivity: .secret)
        // A public drawer as vault import captures it (channel importedFile,
        // bit 30) never reaches the Jev stub; a typed one carrying only bit 18,
        // the reserved locked zone, is not vault-class and may.
        func flagged(_ text: String, _ flags: DrawerFeatureFlags,
                     channel: CaptureChannel = .importedFile) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(content: text, channel: channel, room: "facts",
                latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "vault-author", embeddingModelID: "test-v1",
                eventTime: now, featureFlags: flags, exportability: .public_), now: now)
        }
        let vault = try await flagged("Cy's birthday is June 20.", .isVaultClass)
        let locked = try await flagged("Di's birthday is June 20.", .isLockedZone, channel: .typed)
        // Unmarked public drawers that match the vault-import rule (channel
        // importedFile, actor not the JSON or palace importer), ruling R1 A.
        // Imported before the mark, as an estate the upgrade step has not
        // reached holds it:
        let preUpgrade = try await flagged("Ed's birthday is June 20.", [])
        // Synced from an older peer: the peer's row says vault import and has
        // no bit 30. Through the inbound seam, and through a path without it.
        let importedFile = Int64(CaptureChannel.importedFile.rawValue)
        func peerRow(_ drawer: Drawer, _ bitmap: TypedValue) -> [String: TypedValue] {
            ["id": .text(drawer.id), "addedBy": .text("vault-author"), "operationalBitmap": bitmap]
        }
        let syncedSeam = try await capture("Fay's birthday is June 20.", exportability: .public_)
        let instant = now
        _ = try await InboundSyncStorage(wrapping: storage, now: { instant }).rowStore.upsertSync(table: "drawers",
            values: peerRow(syncedSeam, .bitmap(syncedSeam.operationalBitmap & ~0x3F | importedFile)), conflictColumns: ["id"])
        let syncedRaw = try await capture("Gus's birthday is June 20.", exportability: .public_)
        _ = try await storage.rowStore.upsertSync(table: "drawers",
            values: peerRow(syncedRaw, .bitmap(syncedRaw.operationalBitmap & ~0x3F | importedFile)), conflictColumns: ["id"])
        // A PostgreSQL-shaped row (no repair step there): the bitmap written
        // as int, the type a BIGINT column reads back as. No database runs
        // (Bob 2026-10-05); the gate reads `Drawer.operationalBitmap` whatever
        // the backend, so this proves the type, not PostgreSQL itself.
        let postgres = try await capture("Hal's birthday is June 20.", exportability: .public_)
        _ = try await storage.rowStore.update(table: "drawers",
            values: ["addedBy": .text("vault-author"), "operationalBitmap": .int(postgres.operationalBitmap & ~0x3F | importedFile)],
            where: .eq(Column(table: "drawers", name: "id"), .text(postgres.id)))
        let ruleSources = [preUpgrade, syncedSeam, syncedRaw, postgres]
        let stored = try await kit.estate(for: handle).allDrawers()
        let vaultBit = DrawerFeatureFlags.isVaultClass.rawValue
        for source in ruleSources {
            let row = try #require(stored.first { $0.id == source.id })
            #expect(row.matchesVaultImportRule, "\(source.content)")
            // Only the seam marks the row; the others reach the gate unmarked.
            #expect((row.operationalBitmap & vaultBit != 0) == (source.id == syncedSeam.id), "\(source.content)")
        }
        let extractor = JevDutyExtractor()
        _ = try await kit.activateFactExtractor(extractor, recipeID: "jev-duty-test-v1", for: handle)
        _ = try await kit.runFactExtractionBatch(handle, now: now)

        let seen = await extractor.access
        #expect(seen[open.content]?.permitsLeavingDevice == true)
        #expect(seen[closed.content]?.permitsLeavingDevice == false)
        #expect(seen[relabelled.content]?.permitsLeavingDevice == false)
        #expect(seen[vault.content]?.vaultClass == true && seen[vault.content]?.permitsLeavingDevice == false)
        #expect(seen[locked.content]?.vaultClass == false && seen[locked.content]?.permitsLeavingDevice == true)
        for source in ruleSources {
            #expect(seen[source.content]?.vaultClass == true && seen[source.content]?.permitsLeavingDevice == false,
                    "\(source.content) never reaches the Jev stub")
        }
        let facts = try await kit.estate(for: handle).allKGFacts()
        let bySource = Dictionary(grouping: facts, by: \.sourceDrawerID)
        for public_ in [open.id, locked.id] {
            let jev = try #require(bySource[public_]?.first)
            // The stored operational bitmap is the duty's for a Jev-decided 0.8 (high band, bit 16).
            #expect(jev.isJudgedByJev)
            #expect(jev.operationalBitmap & ~KGFact.factVectorsIndexedFlag == GeniusLocusKit.factOperationalBitmap(
                kind: .specializedModel, assertion: .asserted, confidence: 0.8, judgeSource: .jev))
        }
        for local in [closed.id, relabelled.id, vault.id] + ruleSources.map(\.id) {
            let fact = try #require(bySource[local]?.first)
            #expect(!fact.isJudgedByJev)
            #expect(fact.operationalBitmap & ~KGFact.factVectorsIndexedFlag == GeniusLocusKit.factOperationalBitmap(
                kind: .specializedModel, assertion: .asserted, confidence: 0.42, judgeSource: .local))
        }
    }
}

/// A shaped extractor standing in for the selected chain: it records each
/// source's posture and reports its one candidate as Jev-decided (0.8) when
/// the posture lets the text leave, else as the local judge's (0.42).
private actor JevDutyExtractor: FactExtractor, ShapedFactExtractor {
    nonisolated let spec = FactExtractorModelSpec(providerID: "jev-test", modelID: "jev-shaped-test",
        modelVersion: "1", schemaVersion: "canonical-facts-v1", extractorKind: .specializedModel,
        maximumInputCharacters: 12_000, maximumFactsPerSource: 8)
    private(set) var access: [String: FactSourceAccess] = [:]
    nonisolated func shapeCapabilities() -> [FactShapeCapability] {
        [.init(shapeIDs: FactShapeCatalog.shapes.map(\.id), languages: ["en"], textOnly: true,
            maximumInputTokens: 1024, supportedAssertionKinds: [.asserted], templateAdapterID: "jev-test")]
    }
    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        throw FactExtractionError.invalidRequest("the typed path only")
    }
    func extractShaped(_ request: ShapedFactRequest) async throws -> ShapedFactResult {
        access[request.request.sourceText] = request.sourceAccess
        let leaves = request.sourceAccess.permitsLeavingDevice
        let text = request.request.sourceText
        let name = String(text.prefix { $0 != "'" })
        let candidate = FactCandidate(subject: name, predicate: "birthday_on", object: "June 20",
                                      evidenceQuote: text, confidence: leaves ? 0.8 : 0.42)
        let response = FactExtractionResponse(sourceDigest: request.request.sourceDigest, providerID: spec.providerID,
            modelID: spec.modelID, modelVersion: spec.modelVersion, schemaVersion: spec.schemaVersion,
            candidates: [candidate])
        let value = CanonicalFactValue(shapeID: "birthday", predicateID: "birthday_on", valueType: .date,
            normalizedValue: "--06-20", temporalPrecision: .monthDay, assertionKind: .asserted,
            polarity: .positive, modality: .factual, attribution: "user")
        return ShapedFactResult(response: response,
            canonicalCandidates: [.init(candidate: candidate, canonicalValue: value, judgeSource: leaves ? .jev : .local)],
            coverage: .init(requestedShapeIDs: request.shapeIDs,
                coveredSpansByShape: Dictionary(uniqueKeysWithValues: request.shapeIDs.map { ($0, request.request.eligibleSourceSpans) }),
                complete: true), rejectedReasons: [], outcome: .completeWithResults)
    }
}
