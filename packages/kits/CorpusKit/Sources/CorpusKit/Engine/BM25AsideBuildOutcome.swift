enum BM25AsideBuildOutcome: Sendable {
    case built(BM25ResidentIndex, token: UInt64)
    case gaveWay
    case busy
    case refused
}
