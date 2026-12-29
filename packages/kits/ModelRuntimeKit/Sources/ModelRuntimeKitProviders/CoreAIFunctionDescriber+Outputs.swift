#if os(macOS) && canImport(CoreAI)
import CoreAI

extension CoreAIFunctionDescriber {
    public static func outputs(of function: InferenceFunction) -> [String: CoreAIValueDescription] {
        describe(function.descriptor.outputNames) { name -> NDArrayDescriptor? in
            guard case .ndArray(let array)? = function.descriptor.outputDescriptor(of: name) else { return nil }
            return array
        }
    }
}
#endif
