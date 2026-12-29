#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import Testing

extension FinderEngineLive {
    struct Tally {
        var compared = 0, setDiffering = 0, orderOnly = 0, differingVotes = 0, ruleFailures = 0
        var maxByVariant: [String: (gap: Double, at: String)] = [:]
    }

    static func score(_ tally: inout Tally, span: Reference.Span, explanation: FactRouteExplanation,
                      finders: [FactFinderPackage.Finder], mode: FactRouterThresholdMode) throws {
        var setDiffers = false, orderDiffers = false
        for (name, lab) in span.groups.sorted(by: { $0.key < $1.key }) {
            let place = "\(span.rowID)#\(span.spanIndex) \(name)"
            let detail = try #require(explanation.groups.first { $0.finder == name }, "\(place) has no product group")
            let group = try #require(finders.first { $0.name == name }, "\(place) has no package finder").router
            try labelGaps(&tally, place: place, detail: detail, lab: lab)
            let product = detail.output.send.map(\.template)
            guard product != lab.send else { continue }
            orderDiffers = true
            setDiffers = setDiffers || Set(product) != Set(lab.send)
            try judge(&tally, place, product: product, lab: lab, detail: detail, group: group, mode: mode)
        }
        if setDiffers { tally.setDiffering += 1 } else if orderDiffers { tally.orderOnly += 1 }
    }

    private static func labelGaps(_ tally: inout Tally, place: String, detail: FactRouteGroupDetail,
                                  lab: Reference.Group) throws {
        for (variant, templates) in lab.probabilities.sorted(by: { $0.key < $1.key }) {
            for (template, labP) in templates.sorted(by: { $0.key < $1.key }) {
                let gap = try abs(productP(detail, place: place, variant: variant, template: template) - labP)
                #expect(gap.isFinite, "\(place) \(variant) \(template) label gap is not finite")
                tally.compared += 1
                if gap > tally.maxByVariant[variant]?.gap ?? -1 {
                    tally.maxByVariant[variant] = (gap, "\(place) \(template)")
                }
            }
        }
    }

    private static func judge(_ tally: inout Tally, _ place: String, product: [String], lab: Reference.Group,
                              detail: FactRouteGroupDetail, group: FactRouterGroup,
                              mode: FactRouterThresholdMode) throws {
        var labBytes: [String: [String: UInt8]] = [:], productBytes: [String: [String: UInt8]] = [:]
        for variant in group.variants {
            for template in group.templates {
                let labP = try #require(lab.probabilities[variant]?[template],
                                        "\(place) \(variant) \(template) has no lab probability")
                labBytes[variant, default: [:]][template] = FactSignalQuant.byte(labP)
                productBytes[variant, default: [:]][template] = try FactSignalQuant.byte(
                    productP(detail, place: place, variant: variant, template: template))
            }
        }
        let verdict = FinderRoutingRule.judge(group: group, mode: mode, labBytes: labBytes,
                                              productBytes: productBytes, labSend: lab.send, productSend: product)
        tally.differingVotes += verdict.differingVotes
        if !verdict.passes { tally.ruleFailures += 1 }
        let extra = Set(product).subtracting(lab.send).sorted(), missing = Set(lab.send).subtracting(product).sorted()
        if !extra.isEmpty || !missing.isEmpty {
            print("finders-engine send-differs \(place) extra \(listed(extra)) missing \(listed(missing))")
        }
        for template in extra + missing {
            for variant in group.variants {
                print("finders-engine send-template \(place) \(template) variant \(variant)"
                    + " trusted \(group.trusted[template] ?? "none") lab_byte \(labBytes[variant]?[template] ?? 0)"
                    + " cut \(group.cutBytes[variant]?[template] ?? 0)"
                    + " product_byte \(productBytes[variant]?[template] ?? 0)")
            }
        }
        print("finders-engine rule \(place) clause \(verdict.clause) differing_votes \(verdict.differingVotes)"
            + " beyond_1_byte \(verdict.beyondOneByte) unpaired \(listed(verdict.unpaired))")
    }

    private static func productP(_ detail: FactRouteGroupDetail, place: String, variant: String,
                                 template: String) throws -> Double {
        try #require(detail.variantProbabilities[variant]?.first?[template],
                     "\(place) \(variant) \(template) has no product probability")
    }

    private static func listed(_ templates: [String]) -> String {
        templates.isEmpty ? "-" : templates.joined(separator: ",")
    }
}
#endif
