import SubstrateTypes

public func stamp(_ physical: Int64, _ logical: Int32, _ node: Int32) -> HLC {
    HLC(physicalTime: physical, logicalCount: logical, nodeID: node)
}
