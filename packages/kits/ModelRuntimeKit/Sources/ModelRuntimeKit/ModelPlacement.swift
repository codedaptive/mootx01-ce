import Foundation

/// Where one model load landed: the unit it asked for, the unit it loaded on,
/// and why it is lower when it is. The unit is the load path taken, not a
/// placement proof: Core AI exposes no query of where a loaded graph runs; a
/// stack sample of the process is the proof (`ANERegionCallOpHandler` for the
/// engine, Metal frames for the GPU). Its Codable keys are the `placements`
/// field of the worker protocol. Rust twin: `model_runtime_kit::ModelPlacement`.
public struct ModelPlacement: Sendable, Equatable, Codable, CustomStringConvertible {
    /// The model's name as its loader logs it (`gliclass finder member age`, `tiny`, ...).
    public let model: String
    /// The unit the load preferred.
    public let requestedUnit: ModelComputeUnit
    /// The unit the load succeeded on.
    public let unit: ModelComputeUnit
    /// Why the model is below its preferred unit: each refused rung as
    /// `<unit>: <first line of its error>`, joined by `; `. Nil on the preferred unit.
    public let fallbackReason: String?

    /// The placement of `model`, which preferred `requestedUnit` and loaded on
    /// `unit`, lower for `fallbackReason`.
    public init(model: String, requestedUnit: ModelComputeUnit, unit: ModelComputeUnit, fallbackReason: String?) {
        self.model = model
        self.requestedUnit = requestedUnit
        self.unit = unit
        self.fallbackReason = fallbackReason
    }

    /// Whether the model loaded below its preferred unit.
    public var fellBack: Bool { fallbackReason != nil }

    /// `<model>: requested <unit>, loaded on <unit>`, with ` (fallback: <reason>)`
    /// when it fell back: the log line's and the status's text, both ports.
    public var description: String {
        let line = "\(model): requested \(requestedUnit.rawValue), loaded on \(unit.rawValue)"
        return fallbackReason.map { line + " (fallback: \($0))" } ?? line
    }
}
