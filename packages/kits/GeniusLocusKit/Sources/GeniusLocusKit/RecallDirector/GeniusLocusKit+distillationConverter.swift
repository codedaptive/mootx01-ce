// GeniusLocusKit+distillationConverter.swift
//
// Part of the recall-hydration representation selector; HydrationRepresentation.swift's
// header describes it.

import ContextDistillLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {
    /// The converter that produces normal distilled renderings: complete-form
    /// v6. Readers that need the converter (CognitionKit recipes, the ARIA
    /// hydration path) take it from here rather than from ContextDistillLib
    /// directly, so the choice of converter is made in exactly one place.
    static var distillationConverter: ContextDistillConverter { .completeFormV6 }
}
