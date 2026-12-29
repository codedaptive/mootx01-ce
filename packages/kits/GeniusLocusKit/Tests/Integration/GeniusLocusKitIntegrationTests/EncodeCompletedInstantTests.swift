import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import SynapseKit
import Testing
@testable import CorpusKit
@testable import GeniusLocusKit

@Suite("EncodeCompletedInstantTests")
struct EncodeCompletedInstantTests {
    @Test func encodeRiderStampsTheDeliveredInstant() async throws {
        let fixed = Date(timeIntervalSince1970: 1_900_000_000.125)
        let seedNow = Date(timeIntervalSince1970: 1_700_000_000)
        let wireNow = Date(timeIntervalSince1970: 1_800_000_000)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "encode-instant-tests"),
            params: EstateProvisionParams(
                estateName: "Encode instant test estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic], now: seedNow)
        let estate = try await kit.estate(for: handle)
        let corpus = try #require(await kit.corpusKits[handle])
        let vectors = try #require(await kit.vectorStores[handle])
        await corpus.dropIngestQueue()
        let queueStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        await corpus.installEncodeInstantQueue(QueueKit(backend: PersistenceKitBackend(storage: queueStorage)))

        let encoder = EncodeInstantSpanEncoder()
        await kit.registerSpanEncoder(encoder, for: handle)
        let bodies = [
            "The reactor maintenance window opens on March 3rd at the Geneva site.",
            "Sarah approved the vendor contract for the Geneva facility yesterday.",
            "Quarterly metrics from Geneva show the Meyrin reactor uptime improved by twelve percent.",
        ]
        var drawers: [Drawer] = []
        for body in bodies {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: body, channel: .typed, room: "encode-instant",
                latticeAnchor: .udc("000"), addedBy: "encode-instant-tests",
                embeddingModelID: "encode-instant-w60", sensitivity: .normal, wing: "engineering"), now: seedNow)
            try await vectors.writeSpanVectors(
                itemID: drawer.id, modelID: encoder.spec.modelID, modelVersion: "1.0",
                spans: [SpanVectorInput(index: 0, int8: [10, 20], scale: 0.1,
                    startWord: 0, endWord: 8, contentVersion: SpanContentVersion.fnv1a64(body))],
                filedAt: seedNow)
            drawers.append(drawer)
        }

        await corpus.setDrainClock { fixed }
        await kit.wireCorpusRoomRollup(corpus, for: handle)
        try await corpus.enqueueChangeBatch(drawers.map {
            (change: .upsert(id: $0.id, revision: 1, digest: CorpusContentDigest.digest($0.content)),
             cursor: nil, writeInstant: wireNow)
        })
        #expect(try await corpus.drainContentQueueOnce() == 3)

        var markers: [AuditEvent] = []
        for drawer in drawers {
            let rowID = try #require(UUID(uuidString: drawer.id))
            markers += try await estate.auditEventsForRow(rowID).filter { $0.verb == DrawerStore.encodeCompleteVerb }
        }
        if ProcessInfo.processInfo.environment["MOOTX01_ENCODE_MARKERS"] == "off" {
            #expect(markers.isEmpty)
        } else {
            #expect(markers.count == 1)
            let marker = try #require(markers.first)
            #expect(marker.hlc.physicalTime == 1_900_000_000_125)
        }

        let rows = try await storage.rowStore.query(table: "vectors", where: nil)
        for drawer in drawers {
            let fingerprints = rows.filter {
                $0["item_id"] == .text(drawer.id) && $0["model_id"] == .text("distillation-features-v1")
            }
            #expect(fingerprints.count == 1, "one fingerprint row for \(drawer.id)")
            let fingerprint = try #require(fingerprints.first)
            #expect(fingerprint["filed_at"] == .timestamp(fixed))
        }
        let containers = rows.filter { $0["kind"] == .int(3) }
        try #require(!containers.isEmpty, "the drain fold must publish container vectors")
        for container in containers {
            #expect(container["filed_at"] == .timestamp(fixed))
        }
        try await kit.close(handle)
    }
}
