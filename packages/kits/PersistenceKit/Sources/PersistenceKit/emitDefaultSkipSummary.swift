package func emitDefaultSkipSummary(table: String, column: String, sink: @escaping LenientScanSkipSink) {
    var log = LenientScanSkipLog(table: table, sink: sink)
    log.record(column: column, failure: "value does not decode", outOfRangeTimestamp: nil)
    log.emit()
}
