extension EstateEncryptionMigrator {
    /// One side of a failed table-complete comparison, with the tables that
    /// differ from `other` singled out so the error names the divergence
    /// instead of dumping two full maps. Each name is quoted by `quotedForDisplay`
    /// (R-67) as it is formatted, after the sort.
    public static func tableCountsDescription(
        _ counts: [TableName: Int], versus other: [TableName: Int]
    ) -> String {
        // Sorted by name (byte order) BEFORE formatting: sorting the formatted
        // "name=count" text would let "=" take part in the order. Quoting is also
        // after the sort: quoted or escaped text would reorder names that differ
        // in a control character or a quote mark.
        let differing = counts
            .filter { other[$0.key] != $0.value }
            .sorted { $0.key < $1.key }
            .map { "\(quotedForDisplay($0.key.text))=\($0.value)" }
        let missing = other.keys
            .filter { counts[$0] == nil }
            .sorted()
            .map { "\(quotedForDisplay($0.text))=absent" }
        let parts = differing + missing
        return parts.isEmpty
            ? "\(counts.count) tables, all matching"
            : "\(counts.count) tables; differing: " + parts.joined(separator: " ")
    }
}
