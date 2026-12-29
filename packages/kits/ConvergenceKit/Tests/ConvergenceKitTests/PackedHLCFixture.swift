import SubstrateTypes
import ConvergenceKit

// MARK: - Helpers

func hlc(physical: Int64, logical: Int32 = 0, node: Int32 = 1) -> PackedHLC {
    PackedHLC(HLC(physicalTime: physical, logicalCount: logical, nodeID: node))
}
