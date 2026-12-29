import FactExtractionKit
import Foundation

extension FactFinderPackage {
    static func checkGliclassBoundaries(member directory: URL, labelTexts: [String: String]) throws {
        let tokens: GliclassPromptTokens
        do { tokens = try GliclassPromptEncoder(tokenizerURL: directory.appendingPathComponent("tokenizer.json")).tokens }
        catch { throw FactExtractionError.invalidRequest("invalid GLiClass finder member") }
        let boundaries = [tokens.openToken, tokens.closeToken]
        guard labelTexts.values.allSatisfy({ GliclassPrompt.reservedMarker(in: $0, among: boundaries) == nil })
        else { throw FactExtractionError.invalidRequest("invalid finder labels") }
    }
}
