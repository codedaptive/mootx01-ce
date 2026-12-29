import PersistenceKit

extension SQLiteBackend {
    func setSkipSummarySink(_ sink: LenientScanSkipSink?) {
        skipSummarySink = sink
    }
}
