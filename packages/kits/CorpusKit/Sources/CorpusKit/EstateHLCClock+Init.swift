import SubstrateTypes
import Synchronization

extension EstateHLCClock {
    /// `queue` is the queue clock's starting generator.
    convenience init(queue: HLCGenerator = HLCGenerator(nodeID: 1)) {
        self.init()
        self.queue.withLock { $0 = queue }
    }
}
