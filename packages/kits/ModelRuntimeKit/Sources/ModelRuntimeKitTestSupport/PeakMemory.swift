import Foundation
#if canImport(Darwin)
import Darwin
#elseif os(Linux)
import Glibc
#endif

public enum PeakMemory {
    private struct Unavailable: Error, CustomStringConvertible {
        let description: String
    }

    public static func bytes(_ method: PeakMemoryMethod) throws -> Int64 {
        #if os(macOS)
        let platform = "macOS"
        #elseif os(Linux)
        let platform = "Linux"
        #elseif os(Windows)
        let platform = "Windows"
        #else
        let platform = ProcessInfo.processInfo.operatingSystemVersionString
        #endif
        let failure = Unavailable(description: "Cannot measure \(method.rawValue) on \(platform)")
        switch method {
        #if canImport(Darwin)
        case .ruMaxrss:
            var usage = rusage()
            guard getrusage(RUSAGE_SELF, &usage) == 0 else { throw failure }
            return Int64(usage.ru_maxrss)
        #elseif os(Linux)
        case .ruMaxrss:
            var usage = rusage()
            guard getrusage(__rusage_who_t(RUSAGE_SELF.rawValue), &usage) == 0 else { throw failure }
            return Int64(usage.ru_maxrss) * 1024
        case .vmHWM:
            let status = try String(contentsOfFile: "/proc/self/status", encoding: .utf8)
            guard let line = status.split(separator: "\n").first(where: { $0.hasPrefix("VmHWM:") }),
                  let value = line.split(whereSeparator: \.isWhitespace).dropFirst().first,
                  let kib = Int64(value) else { throw failure }
            return kib * 1024
        #endif
        #if os(macOS)
        case .physFootprint:
            var info = task_vm_info_data_t()
            var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<integer_t>.size)
            let status = withUnsafeMutablePointer(to: &info) { pointer in
                pointer.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                    task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
                }
            }
            guard status == KERN_SUCCESS else { throw failure }
            return info.ledger_phys_footprint_peak
        #endif
        default:
            throw failure
        }
    }
}
