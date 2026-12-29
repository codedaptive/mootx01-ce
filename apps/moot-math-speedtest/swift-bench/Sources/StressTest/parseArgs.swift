// StressTest/parseArgs.swift
//
// Parses the stress-test command line; exits 2 on a usage error.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

func parseArgs() -> Args {
    var args = Args()
    var allKernels = false
    var i = 1
    let cli = CommandLine.arguments
    while i < cli.count {
        switch cli[i] {
        case "--seed":
            i += 1
            guard i < cli.count else { usage() }
            var s = cli[i]
            if s.hasPrefix("0x") { s = String(s.dropFirst(2)) }
            guard let v = UInt64(s, radix: 16) else {
                FileHandle.standardError.write("invalid seed: \(cli[i])\n".data(using: .utf8)!)
                exit(2)
            }
            args.seed = v
        case "--op":
            i += 1
            guard i < cli.count else { usage() }
            args.op = cli[i]
        case "--kernel":
            i += 1
            guard i < cli.count else { usage() }
            guard let k = KernelSelector.parse(cli[i]) else {
                FileHandle.standardError.write("unknown kernel: \(cli[i])\n".data(using: .utf8)!)
                exit(2)
            }
            args.kernel = k
        case "--all":
            allKernels = true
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
    if args.kernel != nil && allKernels {
        FileHandle.standardError.write("--kernel and --all are mutually exclusive\n".data(using: .utf8)!)
        exit(2)
    }
    return args
}
