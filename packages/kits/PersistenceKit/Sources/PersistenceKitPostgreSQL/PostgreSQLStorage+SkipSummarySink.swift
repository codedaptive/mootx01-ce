import PersistenceKit

extension PostgreSQLStorage {
    func setSkipSummarySink(_ sink: LenientScanSkipSink?) async {
        await backend.setSkipSummarySink(sink)
    }
}
