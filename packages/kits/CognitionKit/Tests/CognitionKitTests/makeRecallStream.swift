// makeRecallStream.swift
//
// A NeuronKit recall stream over fixed rows, as `hybridRecall` returns one.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
@testable import CognitionKit

/// NeuronKit's `RecallStream` over `rows`, paged by `pageSize`, as
/// `hybridRecall` returns one; tests hand it back from a recipe's
/// `hybridRecallHook`. Spelled through `RecipeHooks.HybridRecallStream`
/// because this file also sees LocusKit's `RecallStream`.
func makeRecallStream(rows: [Drawer], pageSize: Int = 50,
                      spanHits: [String: SpanRerankHit] = [:]) -> RecipeHooks.HybridRecallStream {
    RecipeHooks.HybridRecallStream(rows: rows, pageSize: pageSize, spanHits: spanHits)
}
