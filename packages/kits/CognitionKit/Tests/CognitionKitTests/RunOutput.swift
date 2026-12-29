// RunOutput.swift
//
// One recipe call's output, as GLKRecallRecorder compares it.

@testable import GeniusLocusKit
@testable import CognitionKit

/// What a recipe call returned, compared between the real estate and replay.
struct RunOutput: Equatable {
    var precise: [PreciseMatch]?
    var distilled: [DistilledMatch]?
    var discrimination: DistilledDiscriminationLevel?
}
