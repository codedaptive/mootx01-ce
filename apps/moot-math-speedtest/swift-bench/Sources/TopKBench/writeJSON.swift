// TopKBench/writeJSON.swift
//
// Writes the topk-bench report (schema topk-1).

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

func writeJSON(_ ms: [TopKMeasurement], path: String, op: String,
               seed: UInt64, warmupNS: UInt64, measureNS: UInt64,
               quick: Bool) throws
{
    var s = ""
    s += "{\n"
    s += "  \"schema_version\": \"topk-1\",\n"
    s += "  \"language\": \"swift\",\n"
    s += "  \"op\": \"\(op)\",\n"
    s += "  \"date\": \"\(todayDate())\",\n"
    s += "  \"hardware_tag\": \"\(Hardware.tag())\",\n"
    s += String(format: "  \"seed\": \"0x%016llx\",\n", seed)
    s += "  \"timing\": {\n"
    s += "    \"warmup_ms\": \(warmupNS / 1_000_000),\n"
    s += "    \"measure_ms\": \(measureNS / 1_000_000),\n"
    s += "    \"quick_mode\": \(quick ? "true" : "false")\n"
    s += "  },\n"
    s += "  \"measurements\": [\n"
    for (i, m) in ms.enumerated() {
        let comma = i + 1 < ms.count ? "," : ""
        s += "    { \"kernel\": \"\(m.kernel.rawValue)\", \"n\": \(m.n), \"k\": \(m.k), "
        s += "\"iterations\": \(m.iterations), \"ns_per_call_min\": \(m.nsMin), "
        s += "\"ns_per_call_mean\": \(m.nsMean), \"ns_per_call_stddev\": \(m.nsStddev)"
        s += " }\(comma)\n"
    }
    s += "  ]\n"
    s += "}\n"
    try s.write(toFile: path, atomically: true, encoding: .utf8)
}
