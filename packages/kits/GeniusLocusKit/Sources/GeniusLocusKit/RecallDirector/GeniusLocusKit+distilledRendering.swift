// GeniusLocusKit+distilledRendering.swift
//
// Part of the recall-hydration representation selector; HydrationRepresentation.swift's
// header describes it.

import ContextDistillLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {
    /// The inline distilled rendering of one item's content: the converter
    /// receives the complete verbatim text and compacts eligible forms without
    /// selecting away passages. Pure — no I/O or clock. Runs at read time
    /// rather than changing stored content. `limits` bound the reference
    /// expansion inside the distiller and are supplied by the caller; a
    /// limit too small to hold the expansion makes the distiller fall back to
    /// the source text unchanged.
    static func distilledRendering(of content: String, limits: ReferenceExpansionLimits) -> String {
        ContextDistiller(referenceExpansionLimits: limits).distill(
            ContextDistillLib.DistillationInput(original: content),
            converter: distillationConverter
        ).aiText
    }
}
