// Intent-span selection layer (distill_plus_converter.py): the bounded-selection atom limit, read by intentSpan and selectionBudgetFallback.

import Foundation

/// Recall-only structural admission. The 1,500-atom limit applies only when
/// `intentSpan` is called with `bounded: true`. Measured long-document counts are
/// 110–371 atoms in Swift and 110–626 in Rust. The limit leaves about fourfold
/// headroom above the largest Swift count, and about 2.4-fold above the largest
/// Rust count. The count difference is the open known gap G-1 (SPEC § 10).
/// At or below the limit, selection is the unchanged whole-document recipe.
let selectionMaxAtoms = 1500
