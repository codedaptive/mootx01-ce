#if os(macOS) && canImport(CoreAI)
import ModelRuntimeKit

extension ProcessModelRuntime {
    /// The manager whose hosted loads and Tiny take the `mootai` child in
    /// `mootai`. The process slot (`mootaiChild`) gets `manager`, the one
    /// manager holding `processBudgetBytes` for every hosted load, so
    /// production never builds a second; any other slot (a test's) gets a new
    /// manager over a `ProductNativeFactory` on that slot, so its loads reach
    /// the child installed there rather than the process slot's.
    static func manager(over mootai: MootAIChildSlot) -> ModelRuntimeManager {
        guard mootai !== mootaiChild else { return manager }
        return ModelRuntimeManager(limitBytes: processBudgetBytes, hostPolicy: hostPolicy,
            factory: ProductNativeFactory(tiny: tinyFactory(mootai: mootai), mootai: mootai))
    }
}
#endif
