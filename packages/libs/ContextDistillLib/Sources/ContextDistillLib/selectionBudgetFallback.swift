// Intent-span selection layer (distill_plus_converter.py): the complete-source fallback used when the atom count passes selectionMaxAtoms.

import Foundation

func selectionBudgetFallback(_ source: String, atomCount: Int) -> IntentSpanResult {
    IntentSpanResult(core: source, selectedSpans: [[
        "start": 0, "end": source.unicodeScalars.count,
        "start_utf8_byte": 0, "end_utf8_byte": source.utf8.count,
        "kind": "complete-source-budget-fallback",
    ]], selectionDetails: [
        "mode": "resource-budget", "exact_source_spans": true,
        "unsupported_shapes": ["atom-budget"], "compression_skipped": true,
        "unsafe_to_distill": true, "atom_count": atomCount, "atom_limit": selectionMaxAtoms,
    ], projectedTrailer: "")
}
