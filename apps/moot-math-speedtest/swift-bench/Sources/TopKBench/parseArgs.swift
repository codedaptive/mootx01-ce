// TopKBench/parseArgs.swift
//
// Parses the topk-bench command line; exits 2 on a usage error.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

func parseArgs() -> Args {
    var args = Args()
    var i = 1
    let cli = CommandLine.arguments
    while i < cli.count {
        switch cli[i] {
        case "--seed":
            i += 1
            guard i < cli.count else { usage() }
            var s = cli[i]
            if s.hasPrefix("0x") { s = String(s.dropFirst(2)) }
            guard let v = UInt64(s, radix: 16) else { usage() }
            args.seed = v
        case "--kernel":
            i += 1
            guard i < cli.count else { usage() }
            guard let k = KernelSelector.parse(cli[i]) else {
                FileHandle.standardError.write("unknown kernel: \(cli[i])\n".data(using: .utf8)!)
                exit(2)
            }
            args.kernel = k
        case "--metric":
            i += 1
            guard i < cli.count else { usage() }
            guard cli[i] == "hamming" || cli[i] == "jaccard" else {
                FileHandle.standardError.write("unknown metric: \(cli[i])\n".data(using: .utf8)!)
                exit(2)
            }
            args.metric = cli[i]
        case "--n":
            i += 1
            guard i < cli.count else { usage() }
            guard let vs = parseList(cli[i]) else {
                FileHandle.standardError.write("invalid --n list: \(cli[i])\n".data(using: .utf8)!)
                exit(2)
            }
            args.nList = vs
        case "--k":
            i += 1
            guard i < cli.count else { usage() }
            guard let vs = parseList(cli[i]) else {
                FileHandle.standardError.write("invalid --k list: \(cli[i])\n".data(using: .utf8)!)
                exit(2)
            }
            args.kList = vs
        case "--out":
            i += 1
            guard i < cli.count else { usage() }
            args.out = cli[i]
        case "--quick":
            args.quick = true
        case "--help", "-h":
            usage()
        default:
            usage()
        }
        i += 1
    }
    return args
}
