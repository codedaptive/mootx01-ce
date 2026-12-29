// ComputePlacement.swift
//
// Where an encoder's model was loaded to run: the Neural Engine, the GPU or
// the CPU. Both Core AI seams (the Arctic span encoder and the MiniLM cross
// encoder) load on the unit the estate's `encoder` setting asks for
// (`neural-engine` unless an operator chose otherwise) and fall back in the
// order neural-engine, gpu, cpu, recording why. An engine load retries a
// refusal Core AI marks transient first. The activation log lines and the
// estate status print this value, so a model off its requested unit is never
// silent.
//
// The value is the load path the seam took, not a placement proof: Core AI
// exposes no query for where a loaded graph runs, and a preference it
// cannot honour without raising an error is invisible here. A stack sample
// of the serving process (`ANERegionCallOpHandler` / `_ANEClient` frames) is
// the proof of engine placement.
//
// An encoder whose runtime has no such choice (an embedding provider, a
// test double) reports no placement (`nil`).

import Foundation

/// The compute unit an encoder's model was loaded for, and why it is off its
/// requested unit when it is.
public struct ComputePlacement: Sendable, Equatable, CustomStringConvertible {

    /// A compute unit: the one a load asked Core AI for, and the one an
    /// estate's `encoder.compute_unit` / `encoder.bulk_compute_unit` setting
    /// names. The raw values are the setting's and the wire's spelling.
    public enum Unit: String, Sendable, Equatable, CaseIterable {
        /// The Neural Engine preferred.
        case neuralEngine = "neural-engine"
        /// The GPU preferred.
        case gpu
        /// The CPU only.
        case cpu

        /// The units a load requesting `self` tries, in order: `self`, then
        /// every later unit of neural-engine, gpu, cpu.
        public var fallbackOrder: [Unit] {
            Array(Self.allCases.drop(while: { $0 != self }))
        }
    }

    /// The unit the model was loaded for.
    public let unit: Unit
    /// Why the model is off its requested unit (that unit's load error, one
    /// line); `nil` on the requested unit.
    public let fallbackReason: String?

    /// A model loaded on the engine, as requested.
    public static let neuralEngine = ComputePlacement(unit: .neuralEngine, fallbackReason: nil)

    /// A model loaded on the unit it requested.
    public static func on(_ unit: Unit) -> ComputePlacement {
        ComputePlacement(unit: unit, fallbackReason: nil)
    }

    /// A model loaded on `unit` because its requested unit refused it for
    /// `reason`.
    public static func fallback(_ unit: Unit, reason: String) -> ComputePlacement {
        ComputePlacement(unit: unit, fallbackReason: reason)
    }

    /// `neural-engine`, `gpu` or `cpu`, followed by ` (fallback: <reason>)`
    /// when off the requested unit: the text the activation log lines and
    /// the estate status print.
    public var description: String {
        guard let fallbackReason else { return unit.rawValue }
        return "\(unit.rawValue) (fallback: \(fallbackReason))"
    }

    private init(unit: Unit, fallbackReason: String?) {
        self.unit = unit
        self.fallbackReason = fallbackReason
    }
}
