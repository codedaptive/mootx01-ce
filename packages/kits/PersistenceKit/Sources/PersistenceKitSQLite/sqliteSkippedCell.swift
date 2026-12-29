import PersistenceKit

func sqliteSkippedCell(type: ColumnType?, storedText: String) -> (failure: String, outOfRangeTimestamp: String?) {
    switch type {
    case .uuid:
        return ("uuid does not parse", nil)
    case .timestamp:
        guard ISO8601.isOutOfRangeYearText(storedText) else { return ("timestamp does not parse", nil) }
        return ("timestamp is outside 0001-9999", storedText)
    default:
        return ("value does not decode", nil)
    }
}
