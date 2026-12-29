func postgresSkippedCell(storedText: String) -> (failure: String, outOfRangeTimestamp: String?) {
    guard PostgresTimestampCell.isOutOfRangeText(storedText) else { return (storedText, nil) }
    return ("timestamp is outside 0001-9999", storedText)
}
