// Intent-span selection layer (distill_plus_converter.py): code-point and UTF-8 offsets of selected spans.

import Foundation

// MARK: - portableSpanOffsets

/// Attaches explicit UTF-8 byte offsets to code-point-offset spans.
///
/// Mirrors Python's ``_portable_span_offsets``.
/// Accumulates UTF-8 byte counts incrementally across sorted code-point positions
/// to avoid redundant prefix scans.
public func portableSpanOffsets(
    scalars: [Unicode.Scalar],
    spans: [[String: Any]]
) -> [[String: Any]] {
    var posSet = Set<Int>()
    for span in spans {
        if let s = span["start"] as? Int { posSet.insert(s) }
        if let e = span["end"] as? Int { posSet.insert(e) }
    }
    let sortedPositions = posSet.sorted()

    // Mirror Python: byte_offset += len(source[previous:position].encode("utf-8"))
    var utf8Offsets: [Int: Int] = [:]
    var previous = 0
    var byteOffset = 0
    for position in sortedPositions {
        for i in previous ..< position {
            // Each Unicode.Scalar encodes to 1–4 UTF-8 bytes.
            byteOffset += scalars[i].utf8.count
        }
        utf8Offsets[position] = byteOffset
        previous = position
    }

    return spans.map { span in
        var item = span
        let s = (item["start"] as? Int) ?? 0
        let e = (item["end"] as? Int) ?? 0
        item["start_utf8_byte"] = utf8Offsets[s] ?? 0
        item["end_utf8_byte"] = utf8Offsets[e] ?? 0
        return item
    }
}
