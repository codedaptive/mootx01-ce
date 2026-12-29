#if os(macOS) && canImport(CoreAI)
import Darwin
import Foundation
@testable import CorpusKitProviders

/// Process-wide observations; a failed system call must not look like a zero count.
struct ProcessCoreAICensus: Equatable, Encodable {
    let mappedPayloads: Int
    let mappedUnlinked: Int
    let openUnlinkedPayloads: Int
    let aneThreads: Int
    let modelOpens: Int

    static func take() throws -> Self {
        let paths = try mappedPaths()
        var unlinked = 0
        for path in paths {
            var info = stat()
            if lstat(path, &info) != 0 {
                guard errno == ENOENT else { throw failure("lstat", errno) }
                unlinked += 1
            }
        }
        return try Self(mappedPayloads: paths.count, mappedUnlinked: unlinked,
                        openUnlinkedPayloads: openUnlinked(), aneThreads: threads(),
                        modelOpens: CoreAIModelOpens.attempts)
    }

    func line(_ phase: String, extra: [String: Int] = [:], compileOutcome: String? = nil) throws -> String {
        var fields: [String: Any] = ["phase": phase, "mappedPayloads": mappedPayloads,
                                     "mappedUnlinked": mappedUnlinked, "openUnlinkedPayloads": openUnlinkedPayloads,
                                     "aneThreads": aneThreads, "modelOpens": modelOpens]
        for (key, value) in extra { fields[key] = value }
        if let compileOutcome { fields["compileOutcome"] = compileOutcome }
        let data = try JSONSerialization.data(withJSONObject: fields, options: [.sortedKeys])
        return "SPAN_LEAK_LIVE " + String(decoding: data, as: UTF8.self)
    }

    private static func payload(_ path: String) -> Bool {
        let name = (path as NSString).lastPathComponent
        return name.hasPrefix("payload-") && name.hasSuffix(".bin")
    }

    private static func failure(_ call: String, _ code: Int32) -> NSError {
        NSError(domain: "ProcessCoreAICensus.\(call)", code: Int(code))
    }

    private static func mappedPaths() throws -> Set<String> {
        var paths = Set<String>()
        var address: mach_vm_address_t = 0
        while true {
            var size: mach_vm_size_t = 0
            var info = vm_region_basic_info_data_64_t()
            var count = mach_msg_type_number_t(MemoryLayout.size(ofValue: info) / MemoryLayout<natural_t>.size)
            var object: mach_port_t = 0
            let result = withUnsafeMutablePointer(to: &info) {
                $0.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                    mach_vm_region(mach_task_self_, &address, &size, VM_REGION_BASIC_INFO_64, $0, &count, &object)
                }
            }
            if result == KERN_INVALID_ADDRESS { break }
            guard result == KERN_SUCCESS else { throw failure("mach_vm_region", result) }
            if object != MACH_PORT_NULL { mach_port_deallocate(mach_task_self_, object) }
            var buffer = [CChar](repeating: 0, count: Int(MAXPATHLEN))
            if proc_regionfilename(getpid(), address, &buffer, UInt32(buffer.count)) > 0 {
                let path = String(decoding: buffer.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }, as: UTF8.self)
                if payload(path) { paths.insert(path) }
            }
            guard size > 0, address <= UInt64.max - size else { throw failure("region advance", EOVERFLOW) }
            address += size
        }
        return paths
    }

    private static func openUnlinked() throws -> Int {
        let needed = proc_pidinfo(getpid(), PROC_PIDLISTFDS, 0, nil, 0)
        guard needed > 0 else { throw failure("PROC_PIDLISTFDS size", errno) }
        // Leave space for descriptors opened while the process is being sampled.
        var descriptors = [proc_fdinfo](repeating: proc_fdinfo(), count: Int(needed) / MemoryLayout<proc_fdinfo>.size + 128)
        let capacity = descriptors.count * MemoryLayout<proc_fdinfo>.size
        let bytes = descriptors.withUnsafeMutableBytes {
            proc_pidinfo(getpid(), PROC_PIDLISTFDS, 0, $0.baseAddress, Int32(capacity))
        }
        guard bytes > 0, Int(bytes) < capacity else { throw failure("PROC_PIDLISTFDS", errno) }
        var found = 0
        for fd in descriptors.prefix(Int(bytes) / MemoryLayout<proc_fdinfo>.size) where fd.proc_fdtype == UInt32(PROX_FDTYPE_VNODE) {
            var info = vnode_fdinfowithpath()
            let result = proc_pidfdinfo(getpid(), fd.proc_fd, PROC_PIDFDVNODEPATHINFO, &info, Int32(MemoryLayout.size(ofValue: info)))
            // A descriptor may close after the list was collected.
            if result <= 0, errno == EBADF || errno == ENOENT { continue }
            guard result == MemoryLayout.size(ofValue: info) else { throw failure("PROC_PIDFDVNODEPATHINFO", errno) }
            let path = withUnsafeBytes(of: &info.pvip.vip_path) { String(cString: $0.baseAddress!.assumingMemoryBound(to: CChar.self)) }
            if payload(path), info.pvip.vip_vi.vi_stat.vst_nlink == 0 { found += 1 }
        }
        return found
    }

    private static func threads() throws -> Int {
        var list: thread_act_array_t?
        var count: mach_msg_type_number_t = 0
        let result = task_threads(mach_task_self_, &list, &count)
        guard result == KERN_SUCCESS, let list else { throw failure("task_threads", result) }
        defer {
            for index in 0..<Int(count) { mach_port_deallocate(mach_task_self_, list[index]) }
            vm_deallocate(mach_task_self_, vm_address_t(UInt(bitPattern: list)), vm_size_t(Int(count) * MemoryLayout<thread_t>.stride))
        }
        var found = 0
        for index in 0..<Int(count) {
            var info = thread_extended_info_data_t()
            var infoCount = mach_msg_type_number_t(MemoryLayout.size(ofValue: info) / MemoryLayout<natural_t>.size)
            let status = withUnsafeMutablePointer(to: &info) {
                $0.withMemoryRebound(to: integer_t.self, capacity: Int(infoCount)) {
                    thread_info(list[index], thread_flavor_t(THREAD_EXTENDED_INFO), $0, &infoCount)
                }
            }
            // A thread can terminate after task_threads returned its port.
            if status == KERN_INVALID_ARGUMENT { continue }
            guard status == KERN_SUCCESS else { throw failure("thread_info", status) }
            let name = withUnsafeBytes(of: &info.pth_name) { String(cString: $0.baseAddress!.assumingMemoryBound(to: CChar.self)) }
            if name.contains("ANEServicesThread") { found += 1 }
        }
        return found
    }
}
#endif
