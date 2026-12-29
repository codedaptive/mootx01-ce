import Foundation
import PersistenceKit
@testable import LocusKit

struct BatchFixture {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)
    let storage: BatchStorage
    let estate: Estate
    let store: DrawerStore
    static func make() async throws -> BatchFixture {
        let storage = BatchStorage(base: TestStorage.sqlite(TestStorage.tempURL()))
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "batch-owner"), now: now)
        try await storage.open(schema: FactDerivationBindingStore.schemaDeclaration)
        try await storage.open(schema: SchemaDeclaration(kitID: "batch-acceptance", version: 1, tables: [
            TableDeclaration(name: "derivation_acceptance", columns: [.text("work_key_digest"), .text("result_id"), .text("source_revision_digest")], primaryKey: ["work_key_digest"])
        ], indices: []))
        return BatchFixture(storage: storage, estate: estate, store: try await DrawerStore(storage: storage, now: now))
    }
    func drawer(_ text: String) async throws -> Drawer {
        try await estate.capture(CaptureFrame(content: text, channel: .typed, room: "batch-room", latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "batch-agent", embeddingModelID: "minilm-v6"), now: Self.now)
    }
    func fact(_ id: String, source: Drawer, work: String?, sourceID: String? = nil) async throws -> KGFact {
        let fact = KGFact(id: id, subject: "ann", predicate: "works_at", object: id, sourceDrawerID: sourceID ?? source.id, sourceDigest: FactDerivationBindingStore.digest(source.content), filedAt: Self.now)
        try await store.addKGFact(fact)
        if let work {
            let context = FactDerivationPublicationContext(resultID: "result", workKeyDigest: work, sourceRevisionDigest: "revision", expectedContentKind: source.contentKind.rawValue)
            try await FactDerivationBindingStore.publish(context: context, facts: [fact], source: FactDerivationSourceGuard(sourceID: fact.sourceDrawerID, content: source.content, contentKind: source.contentKind.rawValue, adjectiveBitmap: 0, provenance: 0), rowStore: storage.rowStore)
        }
        return fact
    }
    func accept(_ work: String) async throws {
        _ = try await storage.rowStore.insert(table: "derivation_acceptance", values: ["work_key_digest": .text(work), "result_id": .text("result"), "source_revision_digest": .text("revision")])
    }
    func update(_ table: String, id: String, values: [String: TypedValue]) async throws {
        _ = try await storage.rowStore.update(table: table, values: values, where: .eq(Column(table: table, name: "id"), .text(id)))
    }
    func delete(_ table: String, id: String) async throws {
        _ = try await storage.rowStore.delete(table: table, where: .eq(Column(table: table, name: "id"), .text(id)))
    }
}

extension DrawerStore {
    func perFactOracle(_ facts: [KGFact], acceptanceSource: (any FactDerivationAcceptanceSource)?) async throws -> [KGFact] {
        guard !facts.isEmpty else { return [] }
        guard try await FactDerivationBindingStore.hasProtocolSchema(storage: storage, acceptanceSource: acceptanceSource) else { return facts }
        var visible: [KGFact] = []
        for fact in facts {
            let factRows = try await storage.rowStore.query(table: "kg_facts", where: .eq(Column(table: "kg_facts", name: "id"), .text(fact.id)), orderBy: [], limit: 1, offset: nil)
            guard let persisted = factRows.first else { continue }
            let marker = persisted["derivation_result_id"]
            let bindings = try await storage.rowStore.query(table: "fact_derivation_bindings", where: .eq(Column(table: "fact_derivation_bindings", name: "id"), .text(fact.id)), orderBy: [], limit: 1, offset: nil)
            guard let binding = bindings.first else {
                if marker == nil || marker == .null { visible.append(fact) }
                continue
            }
            guard case .text(let resultID)? = binding["result_id"], marker == nil || marker == .null || marker == .text(resultID),
                  case .text(let workDigest)? = binding["work_key_digest"], case .text(let sourceRevisionDigest)? = binding["source_revision_digest"],
                  case .int(let contentKind)? = binding["content_kind"], let source = try await getDrawer(id: fact.sourceDrawerID),
                  source.isFactExtractionSource, source.contentKind.rawValue == Int(contentKind),
                  fact.sourceDigest == FactDerivationBindingStore.digest(source.content) else { continue }
            if let acceptanceSource {
                let pointer = try await acceptanceSource.acceptancePointer(workKeyDigest: workDigest)
                guard let pointer, pointer.resultID == resultID, pointer.sourceRevisionDigest == sourceRevisionDigest else { continue }
            } else {
                let pointers = try await storage.rowStore.query(table: "derivation_acceptance", where: .eq(Column(table: "derivation_acceptance", name: "work_key_digest"), .text(workDigest)), orderBy: [], limit: 1, offset: nil)
                guard let pointer = pointers.first, pointer["result_id"] == .text(resultID), pointer["source_revision_digest"] == .text(sourceRevisionDigest) else { continue }
            }
            visible.append(fact)
        }
        return visible
    }
}
