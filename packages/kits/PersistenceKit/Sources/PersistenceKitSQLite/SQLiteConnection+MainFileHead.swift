// SQLiteConnection+MainFileHead.swift
//
// The main database file's length and first 16 bytes, read through a handle's own VFS file.

import SQLCipher

extension SQLiteConnection {

    /// The main database file's length as the VFS's `xFileSize` reports it (the
    /// file's length, except that SQLite's unix VFS reports a 1-byte file as 0;
    /// callers that must tell a 1-byte file from an empty one check `st_size`
    /// themselves) and, when it holds at least 16 bytes, its first 16 bytes
    /// (empty otherwise), read through `handle`'s OWN descriptor:
    /// `SQLITE_FCNTL_FILE_POINTER` gives the VFS file SQLite opened, then its
    /// `xFileSize` and `xRead`. No descriptor is opened or closed, so no POSIX lock
    /// this process holds on the file is released (closing any descriptor on a file
    /// drops every such lock the process holds on it, another connection's
    /// exclusive lock included). The read takes no lock and decodes nothing: it is
    /// the raw header, as `detectEstateFileState` reads it. nil when the handle has
    /// no open main file or a VFS call fails.
    static func mainFileHead(of handle: OpaquePointer) -> (size: Int64, head: [UInt8])? {
        var file: UnsafeMutablePointer<sqlite3_file>?
        let rc = withUnsafeMutablePointer(to: &file) {
            sqlite3_file_control(handle, "main", SQLITE_FCNTL_FILE_POINTER, UnsafeMutableRawPointer($0))
        }
        // A null `pMethods` means SQLite has not opened the file.
        guard rc == SQLITE_OK, let file, let methods = file.pointee.pMethods,
              let fileSize = methods.pointee.xFileSize, let read = methods.pointee.xRead
        else { return nil }
        var size: sqlite3_int64 = 0
        guard fileSize(file, &size) == SQLITE_OK else { return nil }
        let headLength = 16
        guard size >= Int64(headLength) else { return (size, []) }
        var head = [UInt8](repeating: 0, count: headLength)
        let readRC = head.withUnsafeMutableBytes { read(file, $0.baseAddress, Int32(headLength), 0) }
        guard readRC == SQLITE_OK else { return nil }
        return (size, head)
    }

    /// `mainFileHead(of:)` on this connection's handle; nil when the connection
    /// is closed.
    func mainFileHead() -> (size: Int64, head: [UInt8])? {
        guard let handle else { return nil }
        return Self.mainFileHead(of: handle)
    }
}
