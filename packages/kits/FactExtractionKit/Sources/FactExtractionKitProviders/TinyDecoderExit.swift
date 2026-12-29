import FactExtractionKit

struct TinyDecoderExit: Error, Equatable {
    enum Kind: Equatable {
        case stopToken(Int32), cacheCapacity, maximumNewTokens
    }

    let kind: Kind
    let generated: Int

    func refusal(scalars: Int) -> FactExtractionError {
        let reason = switch kind {
        case .stopToken(let id): "stop token \(id)"
        case .cacheCapacity: "cache capacity"
        case .maximumNewTokens: "maximum new tokens"
        }
        return .needsSubdivision("output ended without a complete JSON object: exit \(reason), "
            + "\(generated) tokens generated, \(scalars) scalars decoded")
    }
}
