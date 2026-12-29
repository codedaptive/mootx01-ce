// AriaV2GeniusLocusLensLowerAuthority+RuleData.swift — wire objects of the rule, concept and complexity lenses.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import ServingLib
import SubstrateML
import SubstrateTypes

extension AriaV2GeniusLocusLensLowerAuthority {
    func associationData(_ output: AssociationRules.Output) -> JSONValue {
        .object([
            "rules": .array(output.rules.map {
                .object([
                    "antecedent": .string($0.antecedent),
                    "consequent": .string($0.consequent),
                    "support": .double($0.support),
                    "confidence": .double($0.confidence),
                    "lift": .double($0.lift),
                    "conviction": .double($0.conviction),
                    "leverage": .double($0.leverage),
                    "exemplarDrawerIDs": .array($0.exemplarDrawerIDs.map {
                        .string($0.lowercased())
                    }),
                ])
            }),
            "drawerCount": .integer(Int64(output.drawerCount)),
            "labelOverflow": .bool(output.labelOverflow),
        ])
    }

    func conceptsData(_ output: FormalConcepts.Output) -> JSONValue {
        .object([
            "concepts": .array(output.concepts.map { concept in
                var row: [String: JSONValue] = [
                    "intent": .array(concept.intent.map(JSONValue.string)),
                    "extentDrawerIDs": .array(concept.extentDrawerIDs.map {
                        .string($0.lowercased())
                    }),
                    "support": .integer(Int64(concept.support)),
                ]
                if let stability = concept.stability { row["stability"] = .double(stability) }
                return .object(row)
            }),
            "drawerCount": .integer(Int64(output.drawerCount)),
            "coverDeltas": .array(output.coverDeltas.coverDeltas.map {
                .object([
                    "lowerIntent": .array($0.lowerIntent.map(attributeString).sorted().map(JSONValue.string)),
                    "addedAttributes": .array($0.addedAttributes.map(attributeString).sorted().map(JSONValue.string)),
                ])
            }),
            "implications": .array(output.implications.implications.map {
                .object([
                    "premise": .array($0.premise.map(attributeString).sorted().map(JSONValue.string)),
                    "conclusion": .array($0.conclusion.map(attributeString).sorted().map(JSONValue.string)),
                ])
            }),
            "implicationsTruncated": .bool(output.implications.isTruncated),
        ])
    }

    private func attributeString(_ attribute: FormalAttribute) -> String {
        "\(attribute.namespace).\(attribute.key)=\(attribute.value)"
    }

    func aprioriData(_ rules: [AprioriRule]) -> JSONValue {
        .object([
            "rules": .array(rules.map {
                .object([
                    "antecedent": .array($0.antecedent.map { .string("\($0)") }),
                    "consequent": .string("\($0.consequent)"),
                    "support": .double($0.support),
                    "confidence": .double($0.confidence),
                    "lift": .double($0.lift),
                    "evidenceCount": .integer(Int64($0.evidenceCount)),
                ])
            }),
        ])
    }

    func complexityData(_ output: ComplexityOutput) -> JSONValue {
        var result: [String: JSONValue] = [
            "entropyA": .double(Double(output.result.entropyA)),
        ]
        if let entropyB = output.result.entropyB { result["entropyB"] = .double(Double(entropyB)) }
        if let mutualInformation = output.result.mutualInformation {
            result["mutualInformation"] = .double(Double(mutualInformation))
        }
        return .object([
            "totalCount": .integer(Int64(output.totalCount)),
            "result": .object(result),
        ])
    }
}
