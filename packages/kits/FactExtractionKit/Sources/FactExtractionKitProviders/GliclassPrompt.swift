import FactExtractionKit
import Foundation
import ModelRuntimeKit

public enum GliclassPrompt {
    public static let reservedMarkers = ["<<LABEL>>", "<<SEP>>", "[CLS]", "[SEP]"]
    public static let maximumWindows = 32

    public static func reservedMarker(in text: String) -> String? {
        reservedMarker(in: text, among: reservedMarkers)
    }

    public static func reservedMarker(in text: String, among markers: [String]) -> String? {
        let scalars = Array(text.unicodeScalars)
        return markers.first { marker in
            let needle = Array(marker.unicodeScalars)
            guard scalars.count >= needle.count else { return false }
            return (0...(scalars.count - needle.count)).contains { start in
                scalars[start..<(start + needle.count)].elementsEqual(needle)
            }
        }
    }

    public static func windows(ids: [Int32], specialMask: [Bool], limit: Int, separator: Int32) throws -> [[Int32]] {
        guard ids.count == specialMask.count,
              let marker = ids.firstIndex(of: separator) else { throw RuntimeFailure.inferenceFailed }
        let start = marker + 1
        var end = ids.count
        while end > start && specialMask[end - 1] { end -= 1 }
        let overhead = start + ids.count - end
        let capacity = limit - overhead
        guard capacity > 0 else { throw RuntimeFailure.requestLimitExceeded }
        if ids.count <= limit { return [ids] }
        let overlap = min(32, capacity / 4), stride = capacity - overlap
        guard end - start <= capacity + stride * (maximumWindows - 1) else { throw RuntimeFailure.requestLimitExceeded }
        var windows: [[Int32]] = [], cursor = start
        while cursor < end {
            let stop = min(cursor + capacity, end)
            windows.append(Array(ids[..<start]) + Array(ids[cursor..<stop]) + Array(ids[end...]))
            if stop == end { break }
            cursor = stop - overlap
        }
        return windows
    }

    public static func window(_ ids: [Int32], labelCount: Int, tokens: GliclassPromptTokens,
                              textFeatures: Bool) throws -> GliclassWindow {
        guard let separator = ids.firstIndex(of: tokens.separator) else { throw RuntimeFailure.inferenceFailed }
        let starts = ids.indices.filter { ids[$0] == tokens.label }
        guard starts.count == labelCount else { throw RuntimeFailure.inferenceFailed }
        let lastEnd = textFeatures ? separator : ids.count
        let spans = try starts.indices.map { n -> Range<Int> in
            let end = n + 1 < starts.count ? starts[n + 1] : lastEnd
            guard end > starts[n] else { throw RuntimeFailure.inferenceFailed }
            return starts[n]..<end
        }
        return GliclassWindow(ids: ids, labelSpans: spans, separator: separator)
    }
}
