#if os(macOS) && canImport(CoreAI)
import CoreAI

extension CoreAIScalar {
    init(_ type: NDArray.ScalarType) {
        self = switch type {
        case .int16: .int16
        case .int32: .int32
        case .float16: .float16
        case .float32: .float32
        default: .other
        }
    }
}
#endif
