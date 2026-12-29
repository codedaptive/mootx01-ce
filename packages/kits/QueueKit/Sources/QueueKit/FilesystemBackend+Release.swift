import Foundation

#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

extension FilesystemBackend {
    public func release(_ jobID: JobID, session: SessionID) async throws {
        try QueueIdentifier.validate(jobID.rawValue)
        guard let name = try claimedFileName(for: jobID) else {
            throw QueueError.jobNotFound(jobID)
        }
        let src = curDir.appendingPathComponent(name).path
        let dst = newDir.appendingPathComponent(name).path
        let err = Self.renameNoReplace(src, dst)
        if err == ENOENT {
            throw QueueError.jobNotFound(jobID)
        }
        if err != 0 {
            throw QueueError.renameFailed(
                from: src, to: dst,
                underlying: NSError(domain: NSPOSIXErrorDomain, code: Int(err), userInfo: nil))
        }
        let dfd = newDir.path.withCString { open($0, O_RDONLY) }
        if dfd >= 0 {
            _ = fsync(dfd)
            close(dfd)
        }
    }
}
