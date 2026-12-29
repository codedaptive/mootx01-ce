// MLBench/writeReport.swift
//
// Writes the ml-bench report (schema ml-1).

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func writeReport(out: URL, seed: UInt64, quick: Bool, measurements: [Measurement]) throws {
    let df = DateFormatter()
    df.dateFormat = "yyyy-MM-dd"
    df.timeZone = TimeZone(identifier: "UTC")
    let date = df.string(from: Date())
    let hw = Hardware.tag()
    let (warmupMs, measureMs) = quick ? (5, 20) : (50, 200)
    var s = ""
    s += "{\n"
    s += "  \"schema_version\": \"ml-1\",\n"
    s += "  \"language\": \"swift\",\n"
    s += "  \"op\": \"substrate_ml\",\n"
    s += "  \"date\": \"\(date)\",\n"
    s += "  \"hardware_tag\": \"\(hw)\",\n"
    s += "  \"seed\": \"0x\(String(seed, radix: 16, uppercase: false).padded(to: 16))\",\n"
    s += "  \"timing\": {\n"
    s += "    \"warmup_ms\": \(warmupMs),\n"
    s += "    \"measure_ms\": \(measureMs),\n"
    s += "    \"quick_mode\": \(quick ? "true" : "false")\n"
    s += "  },\n"
    s += "  \"measurements\": [\n"
    for (i, m) in measurements.enumerated() {
        let comma = i + 1 < measurements.count ? "," : ""
        s += "    { \"algorithm\": \"\(m.algorithm)\", \"params\": \"\(m.params)\", \"iterations\": \(m.iterations), \"ns_per_call_min\": \(m.nsPerCallMin), \"ns_per_call_mean\": \(m.nsPerCallMean), \"ns_per_call_stddev\": \(m.nsPerCallStddev) }\(comma)\n"
    }
    s += "  ]\n"
    s += "}\n"
    try FileManager.default.createDirectory(
        at: out.deletingLastPathComponent(), withIntermediateDirectories: true)
    try s.write(to: out, atomically: true, encoding: .utf8)
}
