// MLBench/parseSeed.swift
//
// Parses --seed; exits 2 on a bad value.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func parseSeed(_ s: String) -> UInt64 {
    let stripped = s.hasPrefix("0x") || s.hasPrefix("0X") ? String(s.dropFirst(2)) : s
    guard let v = UInt64(stripped, radix: 16) else { FileHandle.standardError.write("bad seed: \(s)\n".data(using: .utf8)!); exit(2) }
    return v
}
