import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import ServingLib

extension AriaV2CognitionCatalogService {
    public func recipes(_ request: AriaV2CognitionCatalogRequest, signals: [SignalCapability] = []) throws -> JSONValue {
        try validate(request)
        let allRecipes = RecipeCatalog.all
        if request.verbose {
            // Verbose: include required_capabilities for each recipe.
            let fullRecipes = allRecipes.map { recipe in
                JSONValue.object([
                    "name": .string(recipe.name),
                    "version": .string(recipe.version),
                    "description": .string(recipe.description),
                    "required_capabilities": .array(
                        recipe.requiredCapabilities.map { .string("\($0)") }),
                ])
            }
            // Compact text lists capability requirements per recipe so the
            // "requires: " lines satisfy the v1-parity assertion in tests.
            let capsLines = allRecipes.compactMap { recipe -> String? in
                guard !recipe.requiredCapabilities.isEmpty else { return nil }
                let caps = recipe.requiredCapabilities.map { "\($0)" }.joined(separator: ", ")
                return "\(recipe.name) requires: \(caps)"
            }
            let summaryText: String
            if capsLines.isEmpty {
                summaryText = "Listed \(allRecipes.count) recipe(s)."
            } else {
                summaryText = "Listed \(allRecipes.count) recipe(s).\n" + capsLines.joined(separator: "\n")
            }
            return envelope(
                tool: Self.recipesToolName,
                data: .object(["recipes": .array(fullRecipes), "signals": .array(signals.map(\.ariaJSON))]),
                text: summaryText)
        } else {
            // Terse: name, version, description only. required_capabilities omitted.
            let terseRecipes = allRecipes.map { recipe in
                JSONValue.object([
                    "name": .string(recipe.name),
                    "version": .string(recipe.version),
                    "description": .string(recipe.description),
                ])
            }
            let base = envelope(
                tool: Self.recipesToolName,
                data: .object(["recipes": .array(terseRecipes), "signals": .array(signals.map(\.ariaJSON))]),
                text: "Listed \(allRecipes.count) recipe(s).")
            return AriaV2Envelope.applyHint(
                "(terse — pass verbose:true for the full schema row)", to: base)
        }
    }
}
