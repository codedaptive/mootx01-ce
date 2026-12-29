import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

extension TwentyRowEstateFixture {
    /// Create the twenty-row plaintext estate at `estateURL`.
    ///
    /// - Parameter estateURL: Absolute file URL inside a caller-supplied temp
    ///   directory. MUST NOT be inside the real data directory; the guard runs
    ///   first and throws before any file is created.
    /// - Returns: The manifest describing exactly what was written.
    @discardableResult
    public static func generate(
        at estateURL: URL,
        homeDirectory: URL = FileManager.default.homeDirectoryForCurrentUser
    ) async throws -> Manifest {
        // Step zero, before any filesystem write.
        try assertNotProductionPath(estateURL, homeDirectory: homeDirectory)

        try FileManager.default.createDirectory(
            at: estateURL.deletingLastPathComponent(),
            withIntermediateDirectories: true)

        var drawerIDs: [String] = []
        var tierIDs: [Sensitivity: String] = [:]
        var tunnelIDs: [String] = []
        var precedesTunnelID = ""
        var labelToDrawerID: [String: String] = [:]

        // Scope the Estate so its SQLite connection is released before the
        // fact-writing store opens over the same file. Sequential, never
        // concurrent, so two connections never contend for the same WAL.
        do {
            let configuration = EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: estateURL))
            let storage = try SQLiteStorage(configuration: configuration)
            let estate = try await Estate.open(
                storage: storage,
                owner: OwnerCredentials(ownerIdentifier: "twenty-row-fixture"),
                // Temp-dir SQLite counts as durable, so the backend-keyed default
                // would mint into the real login keychain — keep test identities
                // in memory. (This fixture generates structural rows, not signing
                // operations, so a fresh store per generate is fine.)
                identityKeyStore: InMemoryEstateIdentityKeyStore(),
                now: fixedFactInstant)

            for spec in rowSpecs {
                let frame = CaptureFrame(
                    content: spec.content,
                    channel: .typed,
                    room: spec.room,
                    latticeAnchor: .udc("004"),
                    addedBy: "twenty-row-fixture",
                    embeddingModelID: "fixture-model-v1",
                    provenanceSensitivity: spec.provenance,
                    wing: spec.wing
                )
                let drawer = try await estate.capture(frame, now: fixedFactInstant)
                drawerIDs.append(drawer.id)
                labelToDrawerID[spec.label] = drawer.id
                // Only the four anchors claim a tier slot; fillers are normal or
                // elevated and must not overwrite the anchors' ids.
                if spec.label.hasSuffix("-tier") {
                    tierIDs[spec.provenance] = drawer.id
                }
            }

            // Exactly two tunnels. `precedes` has no LocusKit TunnelKind case —
            // the MCP surface maps the kind string "precedes" onto
            // TunnelKind.blocks (see `AriaV2LinkMemoriesRequest.lowerKind` in
            // AriaMcpKit), so the substrate shape of a precedes edge is .blocks
            // carrying the "precedes" label. Matching that here means a consumer
            // reading this fixture sees the same rows moot_link_memories would
            // have written.
            let precedes = TunnelCaptureFrame(
                sourceWing: wings[0], sourceRoom: rooms[0],
                targetWing: wings[0], targetRoom: rooms[1],
                label: "precedes",
                addedBy: "twenty-row-fixture",
                sourceDrawerId: labelToDrawerID["row-normal-tier"],
                targetDrawerId: labelToDrawerID["row-elevated-tier"],
                kind: .blocks
            )
            let precedesTunnel = try await estate.capture(precedes, now: fixedFactInstant)
            precedesTunnelID = precedesTunnel.id
            tunnelIDs.append(precedesTunnel.id)

            let references = TunnelCaptureFrame(
                sourceWing: wings[0], sourceRoom: rooms[0],
                targetWing: wings[2], targetRoom: rooms[3],
                label: "references",
                addedBy: "twenty-row-fixture",
                sourceDrawerId: labelToDrawerID["row-filler-00"],
                targetDrawerId: labelToDrawerID["row-filler-03"],
                kind: .references
            )
            let referencesTunnel = try await estate.capture(references, now: fixedFactInstant)
            tunnelIDs.append(referencesTunnel.id)
        }

        // Facts go in through DrawerStore: KG-fact writes are a store-level verb
        // with no Estate wrapper, same as LocusKit's own KGFact tests use.
        var factIDs: [String] = []
        do {
            let configuration = EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: estateURL))
            let storage = try SQLiteStorage(configuration: configuration)
            let store = try await DrawerStore(storage: storage, now: fixedFactInstant)

            for spec in factSpecs {
                guard let sourceDrawerID = labelToDrawerID[spec.sourceRowLabel] else {
                    throw FixtureError.incompleteManifest(
                        "fact \(spec.label) references unknown row \(spec.sourceRowLabel)")
                }
                let fact = KGFact(
                    id: stableID(spec.label),
                    subject: spec.subject,
                    predicate: spec.predicate,
                    object: spec.object,
                    sourceDrawerID: sourceDrawerID,
                    filedAt: fixedFactInstant
                )
                try await store.addKGFact(fact)
                factIDs.append(fact.id)
            }
        }

        // Every tier the manifest promises must actually be present, or a
        // consumer's force-unwrap on a tier id would fail far from the cause.
        for tier: Sensitivity in [.normal, .elevated, .restricted, .secret] {
            guard tierIDs[tier] != nil else {
                throw FixtureError.incompleteManifest("no drawer at provenance tier \(tier)")
            }
        }

        return Manifest(
            estateURL: estateURL,
            drawerCount: drawerIDs.count,
            factCount: factIDs.count,
            tunnelCount: tunnelIDs.count,
            wings: wings,
            rooms: rooms,
            drawerIDsByProvenanceTier: tierIDs,
            drawerIDs: drawerIDs,
            factIDs: factIDs,
            tunnelIDs: tunnelIDs,
            precedesTunnelID: precedesTunnelID
        )
    }
}
