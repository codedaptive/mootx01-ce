// Test helper for the P14DerivationSyncTests suite: the wait for one observed
// storage change, with no time limit.
import PersistenceKit

/// The first change `changes` yields, or nil when the stream ends first. It prints
/// `firstChange: awaiting <description>` once before it waits, so a change that
/// never comes leaves a line naming it when the runner ends the hung run.
func firstChange(_ changes: AsyncStream<TableChange>, awaiting description: String) async -> TableChange? {
    print("firstChange: awaiting \(description)")
    var iterator = changes.makeAsyncIterator()
    return await iterator.next()
}
