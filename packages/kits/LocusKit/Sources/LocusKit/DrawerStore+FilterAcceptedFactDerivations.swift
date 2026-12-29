import Foundation
import PersistenceKit

private struct FactBinding {
    let resultID: String
    let workDigest: String
    let sourceRevisionDigest: String
    let contentKind: Int
}

private enum FactVisibility {
    case keep
    case drop
    case bound(FactBinding)
}

private struct AcceptedPointer: Equatable {
    let resultID: TypedValue?
    let sourceRevisionDigest: TypedValue?
}

private struct FactSource {
    let drawer: Drawer
    let digest: String
}

extension DrawerStore {
    public func filterAcceptedFactDerivations(_ facts: [KGFact]) async throws -> [KGFact] {
        let acceptanceSource = factDerivationAcceptanceSource
        return try await filterAcceptedFactDerivations(facts, acceptanceSource: acceptanceSource)
    }

    internal func filterAcceptedFactDerivations(_ facts: [KGFact],
        acceptanceSource: (any FactDerivationAcceptanceSource)?) async throws -> [KGFact] {
        guard !facts.isEmpty else { return [] }
        guard try await FactDerivationBindingStore.hasProtocolSchema(
            storage: storage, acceptanceSource: acceptanceSource) else { return facts }
        let ids = Self.distinctByBytes(facts.map(\.id)).map { TypedValue.text($0) }
        let persisted = try await rowsByStoredText(table: "kg_facts", column: "id", values: ids)
        let bindings = try await rowsByStoredText(table: "fact_derivation_bindings", column: "id", values: ids)
        let visibility = facts.map { fact in
            Self.visibility(persisted: persisted[Data(fact.id.utf8)], binding: bindings[Data(fact.id.utf8)])
        }
        let sourceIDs = zip(facts, visibility).compactMap { fact, state -> String? in
            guard case .bound = state else { return nil }
            return fact.sourceDrawerID
        }
        let sources = try await factSources(Self.distinctByBytes(sourceIDs))
        var pointers: [Data: AcceptedPointer] = [:]
        if acceptanceSource == nil {
            pointers = try await storedPointers(Self.distinctByBytes(zip(facts, visibility).compactMap {
                (try? Self.passing($0, $1, sources))?.workDigest
            }))
        }
        var asked = Set<Data>()
        var kept: [KGFact] = []
        for (fact, state) in zip(facts, visibility) {
            if case .keep = state { kept.append(fact); continue }
            guard let binding = try Self.passing(fact, state, sources) else { continue }
            let key = Data(binding.workDigest.utf8)
            if let acceptanceSource, asked.insert(key).inserted {
                pointers[key] = try await acceptanceSource.acceptancePointer(workKeyDigest: binding.workDigest).map {
                    AcceptedPointer(resultID: .text($0.resultID), sourceRevisionDigest: .text($0.sourceRevisionDigest))
                }
            }
            guard pointers[key] == AcceptedPointer(resultID: .text(binding.resultID),
                                                   sourceRevisionDigest: .text(binding.sourceRevisionDigest)) else { continue }
            kept.append(fact)
        }
        return kept
    }

    private static func passing(_ fact: KGFact, _ state: FactVisibility,
                                _ sources: [Data: Result<FactSource, any Error>]) throws -> FactBinding? {
        guard case .bound(let binding) = state,
              let source = try sources[Data(fact.sourceDrawerID.utf8)]?.get(),
              source.drawer.isFactExtractionSource,
              source.drawer.contentKind.rawValue == binding.contentKind,
              fact.sourceDigest == source.digest else { return nil }
        return binding
    }

    private static func visibility(persisted: StorageRow?, binding: StorageRow?) -> FactVisibility {
        guard let persisted else { return .drop }
        let marker = persisted["derivation_result_id"]
        let unmarked = marker == nil || marker == .null
        guard let binding else { return unmarked ? .keep : .drop }
        guard case .text(let resultID)? = binding["result_id"],
              unmarked || marker == .text(resultID),
              case .text(let workDigest)? = binding["work_key_digest"],
              case .text(let sourceRevisionDigest)? = binding["source_revision_digest"],
              case .int(let contentKind)? = binding["content_kind"] else { return .drop }
        return .bound(FactBinding(resultID: resultID, workDigest: workDigest,
                                  sourceRevisionDigest: sourceRevisionDigest, contentKind: Int(contentKind)))
    }

    private static func distinctByBytes(_ texts: [String]) -> [String] {
        var seen = Set<Data>()
        return texts.filter { seen.insert(Data($0.utf8)).inserted }
    }

    private func rowsByStoredText(table: String, column: String,
                                  values: [TypedValue]) async throws -> [Data: StorageRow] {
        let rows = try await storage.rowStore.queryIn(
            table: table, column: Column(table: table, name: column), values: values)
        var byText: [Data: StorageRow] = [:]
        for row in rows {
            guard let text = LocusID.storageText(row[column]) else { continue }
            byText[Data(text.utf8)] = byText[Data(text.utf8)] ?? row
        }
        return byText
    }

    private func factSources(_ sourceIDs: [String]) async throws -> [Data: Result<FactSource, any Error>] {
        try await preferredDrawers(ids: sourceIDs).mapValues { outcome in
            outcome.map { FactSource(drawer: $0, digest: FactDerivationBindingStore.digest($0.content)) }
        }
    }

    private func storedPointers(_ workDigests: [String]) async throws -> [Data: AcceptedPointer] {
        let rows = try await rowsByStoredText(table: "derivation_acceptance", column: "work_key_digest",
                                              values: workDigests.map { .text($0) })
        return rows.mapValues {
            AcceptedPointer(resultID: $0["result_id"], sourceRevisionDigest: $0["source_revision_digest"])
        }
    }
}
