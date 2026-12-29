import PersistenceKit

extension PostgreSQLBackend {
    func setSkipSummarySink(_ sink: LenientScanSkipSink?) {
        skipSummarySink = sink
    }
}
