// ComputePlacement.Unit+SpecializationOptions.swift
//
// The Core AI specialization options a load on each compute unit asks for.

import CorpusKit

import CoreAI

extension ComputePlacement.Unit {
    /// The Core AI options a load on this unit asks for: the engine or the
    /// GPU preferred, or the CPU only.
    var specializationOptions: SpecializationOptions {
        switch self {
        case .neuralEngine: SpecializationOptions(preferredComputeUnitKind: .neuralEngine)
        case .gpu: SpecializationOptions(preferredComputeUnitKind: .gpu)
        case .cpu: .cpuOnly
        }
    }
}
