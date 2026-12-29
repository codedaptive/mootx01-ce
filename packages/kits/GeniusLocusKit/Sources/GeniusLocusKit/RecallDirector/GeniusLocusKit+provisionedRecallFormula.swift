import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    /// The estate-manifest key naming the Ranker formula every scored recall
    /// on the estate applies when the request's Shape names none
    /// (`RecallFormula` raw value). `recall_formula.<wing>` overrides it for
    /// recalls whose frame names that wing, so an estate tunes each wing's
    /// scoring to the kind of information the wing holds.
    static var recallFormulaMetaKey: String { "recall_formula" }
    /// The estate-manifest key carrying the formula parameter table (a JSON
    /// object of numbers keyed by the formula's parameter names);
    /// `recall_formula_params.<wing>` overrides it per wing.
    static var recallFormulaParamsMetaKey: String { "recall_formula_params" }

    /// Read the provisioned Ranker formula and parameter table for a recall:
    /// the wing override when the frame names a wing and the override is
    /// set, else the estate value. An unknown formula name or malformed
    /// parameter JSON fails quiet (nil / empty): a bad provision degrades to
    /// the scoring strategy's default formula, never breaks recall. The
    /// manifest row store is RAM-resident, so the reads are dictionary hits.
    func provisionedRecallFormula(
        estate: LocusKit.Estate, frame: RecallFrame
    ) async -> (formula: RecallFormula?, parameters: [String: Float]) {
        let wing = Self.wingScope(frame.filterChain)
        var formula: RecallFormula? = nil
        if let wing, let raw = try? await estate.meta(key: "\(Self.recallFormulaMetaKey).\(wing)") {
            formula = RecallFormula(rawValue: raw.trimmingCharacters(in: .whitespacesAndNewlines))
        }
        if formula == nil, let raw = try? await estate.meta(key: Self.recallFormulaMetaKey) {
            formula = RecallFormula(rawValue: raw.trimmingCharacters(in: .whitespacesAndNewlines))
        }
        func table(_ key: String) async -> [String: Float]? {
            guard let json = try? await estate.meta(key: key), let data = json.data(using: .utf8),
                  let map = try? JSONDecoder().decode([String: Float].self, from: data) else { return nil }
            return map
        }
        var parameters: [String: Float] = [:]
        if let wing, let wingTable = await table("\(Self.recallFormulaParamsMetaKey).\(wing)") {
            parameters = wingTable
        } else if let estateTable = await table(Self.recallFormulaParamsMetaKey) {
            parameters = estateTable
        }
        return (formula, parameters)
    }
}
