#if os(macOS) && canImport(CoreAI)
import CoreAI

extension CoreAIFunctionDescriber {
    public static func inputs(of function: InferenceFunction) -> [String: CoreAIValueDescription] {
        describe(function.descriptor.inputNames) { name -> NDArrayDescriptor? in
            guard case .ndArray(let array)? = function.descriptor.inputDescriptor(of: name) else { return nil }
            return array
        }
    }
}
#endif
