import Foundation
#if os(macOS) && canImport(CoreAI)
import CoreAI
#endif

extension NuExtractPrefillShape {
    static func fixedWidth(assetURL: URL) -> Int? {
        #if os(macOS) && canImport(CoreAI)
        guard let summary = try? AIModelAsset(contentsOf: assetURL).summary(includingStatistics: false),
              let prefill = summary.functions.first(where: { $0.name == "prefill_b" }),
              let ids = prefill.inputs.first(where: { $0.name == "input_ids" }) else { return nil }
        return width(typeName: ids.typeName)
        #else
        return nil
        #endif
    }

    static func width(typeName: String) -> Int? {
        guard typeName.hasSuffix(")"), let open = typeName.lastIndex(of: ","),
              typeName[..<open].contains("(") else { return nil }
        let dimensions = typeName[typeName.index(after: open)..<typeName.index(before: typeName.endIndex)]
            .split(separator: "×").map { Int($0.trimmingCharacters(in: .whitespaces)) }
        guard dimensions.count == 2, dimensions[0] == 1, let width = dimensions[1], width > 0 else { return nil }
        return width
    }
}
