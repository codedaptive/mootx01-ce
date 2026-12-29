extension SpanEncodeDuty {

    static func spanEncodeGroups(_ ranges: [Range<Int>], maxSpans: Int) -> [Range<Int>] {
        var groups: [Range<Int>] = []
        var start = 0
        var spans = 0
        for (index, range) in ranges.enumerated() {
            if index > start, spans + range.count > maxSpans {
                groups.append(start..<index)
                start = index
                spans = 0
            }
            spans += range.count
        }
        if start < ranges.count { groups.append(start..<ranges.count) }
        return groups
    }
}
