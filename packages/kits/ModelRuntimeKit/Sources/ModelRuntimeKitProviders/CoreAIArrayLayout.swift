#if os(macOS) && canImport(CoreAI)
import CoreAI

protocol CoreAIArrayLayout {
    var shape: [Int] { get }
    var scalarType: NDArray.ScalarType { get }
}

extension NDArrayDescriptor: CoreAIArrayLayout {}
#endif
