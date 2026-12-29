import Foundation
import PersistenceKit
@_spi(Testing) @testable import GeniusLocusKit

/// What a receiver held when `acceptTransferredDerivation` did not accept
/// `result`: the gate that decided it as the receiver recorded it
/// (`receiverAcceptanceDecision(for:)`, with its reason), "no source row" when
/// the receiver's source lookup finds no drawer row for `sourceID`, and how many
/// of the result's rows sent by the producer (`sent`, keyed by table) it holds
/// in `kg_facts`, `fact_derivation_bindings`, `kg_fact_canonical_values` and
/// `derivation_result_parts`.
func acceptanceDiagnosis(_ kit: GeniusLocusKit, _ handle: EstateHandle, storage: any Storage,
                         result: DerivationResult, sourceID: String, sent: [String: [StorageRow]]) async throws -> String {
    func rows(_ table: String) async throws -> [StorageRow] {
        try await storage.rowStore.query(table: table, where: nil, orderBy: [], limit: nil, offset: nil)
    }
    let decision = await kit.receiverAcceptanceDecision(for: handle)
    var notes = [decision.map { "stage: \($0.stage.rawValue) \($0.disposition.rawValue) (\($0.reason ?? "-"))" }
        ?? "no decision recorded"]
    if try await storage.rowStore.query(table: "drawers", where: .idEq(Column(table: "drawers", name: "id"), sourceID),
                                        orderBy: [], limit: 1, offset: nil).isEmpty { notes.append("no source row") }
    let ids = (sent["fact_derivation_bindings"] ?? []).filter { $0["result_id"] == .text(result.resultID) }.compactMap { $0["id"] }
    for (table, key) in [("kg_facts", "id"), ("fact_derivation_bindings", "id"), ("kg_fact_canonical_values", "fact_id")] {
        let held = try await rows(table).compactMap { $0[key] }
        notes.append("\(table): \(ids.filter(held.contains).count)/\(ids.count)")
    }
    let parts = { (held: [StorageRow]) in held.filter { $0["result_id"] == .text(result.resultID) }.count }
    notes.append("derivation_result_parts: \(parts(try await rows("derivation_result_parts")))/\(parts(sent["derivation_result_parts"] ?? []))")
    return "; " + notes.joined(separator: "; ")
}
