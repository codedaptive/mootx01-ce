import Foundation

/// The close step the C1, C2 and C3 tests and the C1 create twin give the production
/// `fillTemp` (`{ fd, b in Migrator.fillTemp(fd, b, close: closeThenReportEIO) }`
/// as the `fill` seam), so the close gate runs inside the production staging. It
/// really closes `fd`, so the descriptor is not leaked, then reports EIO as a
/// close(2) that surfaced a deferred write error would.
public func closeThenReportEIO(_ fd: Int32) -> Int32 {
    _ = Darwin.close(fd)
    return EIO
}
