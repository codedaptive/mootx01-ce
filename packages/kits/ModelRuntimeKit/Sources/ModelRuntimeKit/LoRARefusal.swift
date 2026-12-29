import Foundation

public enum LoRARefusal: Error, Equatable, Sendable, CustomStringConvertible {
    case malformedBaseManifest(reason: String)
    case missingAdapterID(package: String)
    case malformedManifest(adapter: String, reason: String)
    case baseChecksumMismatch(adapter: String, expected: String, found: String)
    case projectionListMismatch(adapter: String, expected: [String], found: [String])
    case tensorNamesMismatch(adapter: String, missing: [String], unexpected: [String])
    case shapeMismatch(adapter: String, tensor: String, expected: [Int], found: [Int])
    case unsupportedDType(adapter: String, tensor: String, dtype: String)
    case rankMismatch(adapter: String, tensor: String, rank: Int)
    case tensorSizeMismatch(adapter: String, tensor: String)
    case malformedTensorFile(adapter: String, reason: String)
    case adapterNotInstalled(adapter: String)
    case noAdapter(requestID: UUID)
    case resourceDenied(adapter: String)
    case adapterInputInStep(input: String)

    public var description: String {
        switch self {
        case let .malformedBaseManifest(reason):
            "base manifest is malformed: \(reason)"
        case let .missingAdapterID(package):
            "adapter package \(package) has no adapter_id"
        case let .malformedManifest(adapter, reason):
            "adapter \(adapter) manifest is malformed: \(reason)"
        case let .baseChecksumMismatch(adapter, expected, found):
            "adapter \(adapter) was trained on base \(found); the resident base is \(expected)"
        case let .projectionListMismatch(adapter, expected, found):
            "adapter \(adapter) lists projections \(found); the base lists \(expected)"
        case let .tensorNamesMismatch(adapter, missing, unexpected):
            "adapter \(adapter) tensor names differ: missing \(missing), unexpected \(unexpected)"
        case let .shapeMismatch(adapter, tensor, expected, found):
            "adapter \(adapter) tensor \(tensor) has shape \(found); expected \(expected)"
        case let .unsupportedDType(adapter, tensor, dtype):
            "adapter \(adapter) tensor \(tensor) has unsupported element type \(dtype)"
        case let .rankMismatch(adapter, tensor, rank):
            "adapter \(adapter) tensor \(tensor) does not have rank \(rank)"
        case let .tensorSizeMismatch(adapter, tensor):
            "adapter \(adapter) tensor \(tensor) byte size does not match its shape"
        case let .malformedTensorFile(adapter, reason):
            "adapter \(adapter) tensor file is malformed: \(reason)"
        case let .adapterNotInstalled(adapter):
            "adapter \(adapter) is not installed"
        case let .noAdapter(requestID):
            "request \(requestID.uuidString.lowercased()) names no adapter"
        case let .adapterInputInStep(input):
            "step input \(input) is an adapter input; the resident base binds it"
        case let .resourceDenied(adapter):
            "adapter \(adapter) does not fit the memory budget"
        }
    }
}
