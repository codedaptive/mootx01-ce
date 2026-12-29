#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit

func tinyArgmax(_ logits: NDArray) throws -> Int32 {
    switch logits.scalarType {
    case .float16:
        guard let values = logits.view(as: Float16.self).contiguousElements,
              !values.isEmpty else {
            throw FactExtractionError.inferenceFailed("NuExtract logits are not contiguous")
        }
        var best = 0
        for index in 1..<values.count where values[index] > values[best] { best = index }
        return Int32(best)
    case .float32:
        guard let values = logits.view(as: Float.self).contiguousElements,
              !values.isEmpty else {
            throw FactExtractionError.inferenceFailed("NuExtract logits are not contiguous")
        }
        var best = 0
        for index in 1..<values.count where values[index] > values[best] { best = index }
        return Int32(best)
    default:
        throw FactExtractionError.inferenceFailed(
            "NuExtract logits use an unsupported scalar type")
    }
}
#endif
