#if os(macOS)
import Darwin

/// The probe's kernel reads: a child's birth identity, authenticated by the
/// pipes it holds, and the resident bytes of the process an identity names.
extension MootAIMemoryProbe {
    /// `SZOMB` of `sys/proc.h`: the process has exited and awaits collection by
    /// its parent. It counts as ended: nothing is reported for it.
    private static let zombieStatus: UInt32 = 5

    /// One kernel read of `pid`'s BSD and task information; nil when the kernel
    /// does not return the whole record (no such process, or no access).
    private static func taskAllInfo(pid: pid_t) -> proc_taskallinfo? {
        var info = proc_taskallinfo()
        guard let size = Int32(exactly: MemoryLayout<proc_taskallinfo>.size) else { return nil }
        let count = proc_pidinfo(pid, PROC_PIDTASKALLINFO, 0, &info, size)
        return count == size ? info : nil
    }

    /// A live direct child's birth identity, from one complete BSD/task record.
    private static func childIdentity(pid: pid_t) -> Identity? {
        guard pid > 0, let info = taskAllInfo(pid: pid),
              info.pbsd.pbi_pid == UInt32(bitPattern: pid),
              info.pbsd.pbi_ppid == UInt32(bitPattern: getpid()),
              info.pbsd.pbi_status != zombieStatus else { return nil }
        return Identity(pid: pid, startSeconds: info.pbsd.pbi_start_tvsec, startMicroseconds: info.pbsd.pbi_start_tvusec)
    }

    /// One complete pipe descriptor record; closed, non-pipe, denied and short reads are nil.
    private static func pipeInfo(pid: pid_t, fd: Int32) -> pipe_fdinfo? {
        var info = pipe_fdinfo()
        guard fd >= 0, let size = Int32(exactly: MemoryLayout<pipe_fdinfo>.size),
              proc_pidfdinfo(pid, fd, PROC_PIDFDPIPEINFO, &info, size) == size else { return nil }
        return info
    }

    /// All pipe handles in one complete descriptor list; any unreadable pipe or
    /// truncated list fails closed. The sizing query may include spare entries,
    /// so the result must contain whole records and fit strictly below capacity.
    private static func pipeHandles(pid: pid_t) -> Set<UInt64>? {
        let stride = MemoryLayout<proc_fdinfo>.stride
        let needed = proc_pidinfo(pid, PROC_PIDLISTFDS, 0, nil, 0)
        guard needed > 0, Int(needed) % stride == 0,
              let capacity = Int32(exactly: Int(needed) + stride) else { return nil }
        // One extra slot detects a list that grew enough to fill the buffer.
        var descriptors = [proc_fdinfo](repeating: proc_fdinfo(), count: Int(capacity) / stride)
        let count = descriptors.withUnsafeMutableBytes {
            proc_pidinfo(pid, PROC_PIDLISTFDS, 0, $0.baseAddress, capacity)
        }
        guard count > 0, count < capacity, Int(count) % stride == 0 else { return nil }
        var handles: Set<UInt64> = []
        for descriptor in descriptors.prefix(Int(count) / stride) where descriptor.proc_fdtype == PROX_FDTYPE_PIPE {
            guard let info = pipeInfo(pid: pid, fd: descriptor.proc_fd),
                  info.pipeinfo.pipe_handle != 0 else { return nil }
            handles.insert(info.pipeinfo.pipe_handle)
        }
        return handles
    }

    /// Authenticate this launch's live child by both parent-held pipe peers,
    /// bracketed by matching pid/birth-time/parent/status reads. Keep the two
    /// distinct parent ends open throughout this call. Any incomplete, denied or
    /// mismatching kernel read returns nil, without taking the probe's Mutex.
    static func identity(ofChild pid: pid_t, holdingPeersOf parentFDs: [Int32]) -> Identity? {
        guard parentFDs.count == 2, Set(parentFDs).count == 2,
              let before = childIdentity(pid: pid) else { return nil }
        var peers: Set<UInt64> = []
        for fd in parentFDs {
            guard let info = pipeInfo(pid: getpid(), fd: fd),
                  info.pipeinfo.pipe_handle != 0, info.pipeinfo.pipe_peerhandle != 0 else { return nil }
            peers.insert(info.pipeinfo.pipe_peerhandle)
        }
        // A grandchild can inherit these same pipes, but is not our direct child
        // and therefore fails the ppid check in the bracketing identity reads.
        guard peers.count == 2, let handles = pipeHandles(pid: pid), peers.isSubset(of: handles),
              childIdentity(pid: pid) == before else { return nil }
        return before
    }

    /// The resident bytes of the process `identity` names; nil when that
    /// process has ended (a zombie counts as ended), the pid now names another
    /// process (the start time differs), or the kernel does not report them.
    /// Child memory is separate from the parent's. One kernel read validates the
    /// identity and returns the bytes together, so they cannot come from two
    /// different processes.
    static func residentBytes(of identity: Identity) -> Int64? {
        guard identity.pid > 0, let info = taskAllInfo(pid: identity.pid),
              info.pbsd.pbi_pid == UInt32(bitPattern: identity.pid),
              info.pbsd.pbi_start_tvsec == identity.startSeconds,
              info.pbsd.pbi_start_tvusec == identity.startMicroseconds,
              info.pbsd.pbi_status != zombieStatus,
              info.ptinfo.pti_resident_size <= UInt64(Int64.max) else { return nil }
        return Int64(info.ptinfo.pti_resident_size)
    }
}
#endif
