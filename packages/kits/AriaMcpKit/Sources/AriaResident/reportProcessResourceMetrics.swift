// reportProcessResourceMetrics.swift

import IntellectusLib

#if os(macOS) || os(iOS)
import Darwin

/// Emit `server.rss_mb` and `server.cpu_user_ms` for this process, stamped
/// `now`. Called by `reportServerMetrics` after its monitoring gate, on
/// macOS and iOS only: `task_info` is a Mach call.
func reportProcessResourceMetrics(now: Double) {
    // RSS and CPU time via MACH_TASK_BASIC_INFO. Both fields come from the
    // same task_info call so one kernel round-trip covers both.
    var info = mach_task_basic_info()
    var count = mach_msg_type_number_t(
        MemoryLayout<mach_task_basic_info>.size / MemoryLayout<integer_t>.size
    )
    let kr = withUnsafeMutablePointer(to: &info) {
        $0.withMemoryRebound(to: integer_t.self, capacity: 1) {
            task_info(mach_task_self_, task_flavor_t(MACH_TASK_BASIC_INFO), $0, &count)
        }
    }
    if kr == KERN_SUCCESS {
        let rssMB = Double(info.resident_size) / (1024.0 * 1024.0)
        Intellectus.report(.metric(
            name: "server.rss_mb",
            value: rssMB,
            tags: ["kit": "AriaResident"],
            ts: now
        ))

        // user_time is a time_value_t (seconds + microseconds): the total user
        // run time of the task's terminated threads (mach/task_info.h).
        let cpuMs = Double(info.user_time.seconds) * 1000.0
                  + Double(info.user_time.microseconds) / 1000.0
        Intellectus.report(.metric(
            name: "server.cpu_user_ms",
            value: cpuMs,
            tags: ["kit": "AriaResident"],
            ts: now
        ))
    }
}
#endif
