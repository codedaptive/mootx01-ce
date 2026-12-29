// StressTest/writeJSON.swift
//
// Writes one op's stress-test report (schema 2).

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

func writeJSON(_ ms: [Measurement], path: String, op: Op,
               seed: UInt64, warmupNS: UInt64, measureNS: UInt64,
               quick: Bool) throws
{
    var s = ""
    let now = nowISO()
    let date = todayDate()
    let hw = Hardware.tag()
    let sha = gitShortSHA()

    s += "{\n"
    s += "  \"schema_version\": \"2\",\n"
    s += "  \"language\": \"swift\",\n"
    s += "  \"op\": \"\(op.rawValue)\",\n"
    s += "  \"date\": \"\(date)\",\n"
    s += "  \"generated_at\": \"\(now)\",\n"
    s += "  \"hardware_tag\": \"\(hw)\",\n"
    s += "  \"commit_sha\": \"\(sha)\",\n"
    s += String(format: "  \"seed\": \"0x%016llx\",\n", seed)
    s += "  \"timing\": {\n"
    s += "    \"warmup_ms\": \(warmupNS / 1_000_000),\n"
    s += "    \"measure_ms\": \(measureNS / 1_000_000),\n"
    s += "    \"quick_mode\": \(quick ? "true" : "false")\n"
    s += "  },\n"
    s += "  \"platform\": {\n"
    s += "    \"arch\": \"\(platformArch())\",\n"
    #if os(macOS)
    s += "    \"os\":   \"macos\"\n"
    #elseif os(Linux)
    s += "    \"os\":   \"linux\"\n"
    #else
    s += "    \"os\":   \"unknown\"\n"
    #endif
    s += "  },\n"
    s += "  \"measurements\": [\n"
    for (i, m) in ms.enumerated() {
        let comma = i + 1 < ms.count ? "," : ""
        let nsPerElement = m.batchSize > 0 ? Double(m.nsMin) / Double(m.batchSize) : 0.0
        s += "    { \"kernel\": \"\(m.kernel.rawValue)\", \"batch_size\": \(m.batchSize), \"mode\": \"\(m.mode.rawValue)\", "
        s += "\"iterations\": \(m.iterations), \"ns_per_call_min\": \(m.nsMin), "
        s += "\"ns_per_call_mean\": \(m.nsMean), \"ns_per_call_stddev\": \(m.nsStddev), "
        s += String(format: "\"ns_per_element_min\": %.3f", nsPerElement)
        s += " }\(comma)\n"
    }
    s += "  ]\n"
    s += "}\n"
    try s.write(toFile: path, atomically: true, encoding: .utf8)
}
