import Foundation
import ObserverSink

/// Waits until the store holds `expectedRows` rows for the bridge's dropbox, or until five
/// seconds pass. PersistenceStatsSink inserts each sample from an unstructured Task, so the
/// store can trail the emit calls. The wait polls the row count against a deadline. On timeout
/// it writes one line to stderr and returns. PersistenceStatsSink drops a sample while 64 are
/// already in flight, so a burst larger than that never lands and ends at the timeout.
func drainStatsSink(store: StatsStore, expectedRows: Int) async {
    let deadline = ContinuousClock.now.advanced(by: .seconds(5))
    while true {
        let landed = (try? await rowCount(in: store)) ?? 0
        if landed >= expectedRows { return }
        if ContinuousClock.now >= deadline {
            FileHandle.standardError.write(Data(
                "[bridge] stats drain timed out: \(landed) of \(expectedRows) rows in the store\n".utf8))
            return
        }
        try? await Task.sleep(nanoseconds: 20_000_000)
    }
}
