// HydrationRepresentation+resolve.swift
//
// Part of the recall-hydration representation selector; HydrationRepresentation.swift's
// header describes it.

import ContextDistillLib
import Foundation
import LocusKit
import SubstrateML

public extension HydrationRepresentation {
    /// Resolve the hydrated text for `drawer` under this selector. Pure: every
    /// variant is derived from `drawer.content` at read time; nothing is
    /// stored. `limits` are the caller's reference-expansion limits for the
    /// distilled arms; this function supplies no default of its own.
    func resolve(for drawer: Drawer, limits: ReferenceExpansionLimits) -> String {
        switch self {
        case .content:
            return drawer.content
        case .contentTokenized:
            return TokenCompaction.compact(drawer.content)
        case .distilled:
            return GeniusLocusKit.distilledRendering(of: drawer.content, limits: limits)
        case .distilledTokenized:
            return TokenCompaction.compact(
                GeniusLocusKit.distilledRendering(of: drawer.content, limits: limits))
        }
    }
}
