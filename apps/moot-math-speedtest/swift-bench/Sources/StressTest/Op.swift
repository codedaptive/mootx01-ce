// StressTest/Op.swift
//
// The kernel ops stress-test sweeps, with their CLI names.

enum Op: String {
    case hammingDistanceBatch = "hamming_distance_batch"
    case simhashBlockBatch    = "simhash_block_batch"
    case orReduceBatch        = "or_reduce_batch"

    var cliName: String {
        switch self {
        case .hammingDistanceBatch: return "hamming"
        case .simhashBlockBatch:    return "simhash"
        case .orReduceBatch:        return "or_reduce"
        }
    }
    static func parseCLI(_ s: String) -> Op? {
        switch s {
        case "hamming":               return .hammingDistanceBatch
        case "simhash":               return .simhashBlockBatch
        case "or_reduce", "or-reduce": return .orReduceBatch
        default:                       return nil
        }
    }
}
