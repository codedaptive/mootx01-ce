#if os(macOS) && canImport(CoreAI)
import CoreAI

public enum CoreAIFunctionDescriber {
    static func describe<Layout: CoreAIArrayLayout>(
        _ names: [String],
        _ lookup: (String) -> Layout?
    ) -> [String: CoreAIValueDescription] {
        var values: [String: CoreAIValueDescription] = [:]
        for name in names {
            values[name] = lookup(name).map {
                CoreAIValueDescription(shape: $0.shape, scalar: CoreAIScalar($0.scalarType))
            } ?? CoreAIValueDescription(shape: [], scalar: .other)
        }
        return values
    }
}
#endif
