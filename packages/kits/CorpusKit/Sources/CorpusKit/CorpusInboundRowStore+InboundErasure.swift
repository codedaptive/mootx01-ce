import SubstrateTypes

extension CorpusInboundRowStore {
    /// A peer's erasure row, read and checked before any transaction opens.
    struct InboundErasure: Sendable {
        let sourceID: String
        let stamp: HLC
    }
}
