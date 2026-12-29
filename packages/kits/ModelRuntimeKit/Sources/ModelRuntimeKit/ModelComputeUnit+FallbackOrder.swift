import Foundation

extension ModelComputeUnit {
    /// The units a load preferring `self` tries, in order: `self`, then every
    /// later unit of neural-engine, gpu, cpu. Rust twin:
    /// `model_runtime_kit::ModelComputeUnit::fallback_order`.
    public var fallbackOrder: [ModelComputeUnit] {
        Array(Self.allCases.drop(while: { $0 != self }))
    }
}
