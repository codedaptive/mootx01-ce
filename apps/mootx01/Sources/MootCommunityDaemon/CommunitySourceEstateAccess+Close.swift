// CommunitySourceEstateAccess+Close.swift
// SourceEstateAccess.close(): release the exclusive lock and close the connection.

import Foundation
import MootProductIdentity
import OSLog
import SQLCipher
import MootDaemonProvider

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.SourceEstateAccess")

extension CommunitySourceEstateAccess {

    /// Close the estate. After this call, no open authority exists for it.
    ///
    /// Idempotent: calling `close` on an already-closed access object is a no-op.
    public func close() async throws {
        guard let h = handle else { return }
        sqlite3_close(h)
        self.handle = nil
        log.debug("closed: \(self.estateURL.lastPathComponent)")
    }
}
