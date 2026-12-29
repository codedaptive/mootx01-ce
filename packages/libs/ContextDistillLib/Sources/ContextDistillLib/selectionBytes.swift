// Intent-span selection layer (distill_plus_converter.py): the UTF-8 size of a selection.

import Foundation

// MARK: - selectionBytes

/// Computes the byte size of a candidate selection, including inter-atom gaps.
///
/// Gaps of pure whitespace contribute their literal UTF-8 byte count. Every other
/// gap contributes 2 bytes. renderExact emits "\n\n" for those gaps, except between
/// two atoms of the same named-peer turn, where it emits " " (1 byte). This
/// function still counts 2 bytes there. The oracle's _selection_bytes does the same.
///
/// Mirrors Python's ``_selection_bytes``.
public func selectionBytes(
    scalars: [Unicode.Scalar],
    atoms: [IntentAtom],
    selected: Set<Int>
) -> Int {
    let chosen = atoms.filter { selected.contains($0.atomID) }
        .sorted { $0.start < $1.start }
    guard !chosen.isEmpty else { return 0 }
    var size = chosen.reduce(0) { $0 + $1.text.utf8.count }
    for (left, right) in zip(chosen, chosen.dropFirst()) {
        let gapScalars = Array(scalars[left.end ..< right.start])
        // Mirror Python: if not gap.strip() use len(gap.encode("utf-8")) else 2.
        // isPythonWhitespace is Python's str.isspace() set, so it includes U+001C-U+001F
        // and a gap made only of those scalars counts as whitespace here.
        let gapIsWhitespace = gapScalars.allSatisfy { isPythonWhitespace($0) }
        if gapIsWhitespace {
            var gapBytes = 0
            for sc in gapScalars { gapBytes += sc.utf8.count }
            size += gapBytes
        } else {
            // Non-whitespace gap: 2 bytes, the size of "\n\n" (see the doc comment above).
            size += 2
        }
    }
    return size
}
