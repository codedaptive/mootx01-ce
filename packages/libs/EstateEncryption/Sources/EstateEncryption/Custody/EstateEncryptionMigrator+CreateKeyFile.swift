import Foundation

#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    /// Write `key` as a NEW key file in `directory`, creating the directory
    /// if it is missing. The write is atomic with no exception: the key path
    /// never shows a partly written key, and there is no non-atomic fallback.
    ///
    /// 0. A key directory that cannot be created is `installKeyUnavailable`
    ///    with `create dir: <os text>`; nothing is staged.
    /// 1. Stage: the key is written to a temp `.db.key.create-<16 lowercase hex>`
    ///    (CSPRNG) in `directory`, created `O_CREAT | O_EXCL | O_NOFOLLOW`, 0600,
    ///    then `fill(fd, key)` pins the mode, writes every byte, fsyncs and
    ///    closes. A temp name already taken is retried with a new one, eight
    ///    attempts in all. Exhaustion, and every other staging failure, is
    ///    `installKeyUnavailable` with `create: <os text>`; a staging EEXIST is
    ///    never reported as an existing key, because nothing at the key path was
    ///    looked at.
    /// 2. Publish: `publish(temp, keyPath)` makes the key path a second hard link
    ///    to the temp. A link fails on ANY entry at the key path, a dangling
    ///    symlink included, so an entry that appeared after the caller's `lstat`
    ///    is classified and reported, never replaced or followed: a link,
    ///    directory or other entry is `installKeyPathOccupied`, anything else
    ///    `installKeyExists`, and the entry is left as it is.
    /// 3. A link refused with EPERM, EXDEV, ENOTSUP or EOPNOTSUPP (see
    ///    `linksUnsupported`) means the key directory cannot hold a hard link.
    ///    There is no fallback: the create refuses with `installKeyUnavailable`
    ///    at the key path, detail `InstallKeyPhrase.keyLinksUnsupported(<os
    ///    text>)`. The temp is unlinked (best effort, as below) and nothing is
    ///    written at the key path (SPEC § 8.2, K-2).
    /// 4. Any other errno of the link is
    ///    `installKeyUnavailable` with `create: <os text>`. The temp's unlink is
    ///    attempted on every path and is best effort: after a failed stage or
    ///    publish, the earlier error is the one reported, and a temp whose
    ///    unlink failed stays as a stale temp (below). After a successful
    ///    publish, a failed unlink of the temp or a failed fsync of `directory`
    ///    is `installKeyUnavailable` with `create: <os text>`, and the key file
    ///    stays in place.
    ///
    /// Stale temps: a crash before publish, or between the link and the unlink
    /// (when the temp is a second link to the key), or a cleanup unlink that
    /// fails, leaves a `.db.key.create-*` entry. Nothing sweeps it and no
    /// load, read or create reads it. Like a stale `.db.key.repair-*` temp,
    /// `removeInstallKey` reports it as `installKeyDirectoryInUse` naming it
    /// (R-45); deleting it by hand clears the refusal.
    ///
    /// `fill` and `publish` are the seams the tests use to observe the temp and
    /// force a staging or publish failure; `fill` owns `fd` and closes it, and
    /// both return 0 or an errno. Production takes the defaults: `fillTemp` and
    /// the hard link.
    static func createKeyFile(
        _ key: Data, inDirectory directory: URL,
        fill: (Int32, Data) -> Int32 = { fillTemp($0, $1) },
        publish: (String, String) -> Int32 = { temp, final in
            linkat(AT_FDCWD, temp, AT_FDCWD, final, 0) == 0 ? 0 : errno
        }
    ) throws {
        let url = installKeyURL(inDirectory: directory)
        func unavailable(_ code: Int32) -> MigrationError {
            .installKeyUnavailable(path: url.path, detail: "create: \(osErrorText(code: code))")
        }
        do {
            try FileManager.default.createDirectory(
                at: directory, withIntermediateDirectories: true)
        } catch {
            throw MigrationError.installKeyUnavailable(
                path: url.path, detail: "create dir: \(osErrorText(error))")
        }

        // Stage. O_EXCL: the temp name is fresh. O_NOFOLLOW: it is never a link
        // elsewhere. O_CLOEXEC: the descriptor holding the key is not inherited
        // by a child process.
        var tempPath = ""
        var fd: Int32 = -1
        for _ in 0..<8 {
            tempPath = directory.appendingPathComponent(
                ".db.key.create-\(randomHex16())").path
            fd = open(tempPath, O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0o600)
            if fd >= 0 { break }
            let code = errno
            if code != EEXIST { throw unavailable(code) }
        }
        // All eight names taken: a staging failure, not a key at the key path.
        guard fd >= 0 else { throw unavailable(EEXIST) }

        let filled = fill(fd, key)
        var published: Int32 = 0
        if filled == 0 {
            published = publish(tempPath, url.path)
        }
        // The temp's unlink is attempted on every path, best effort. An earlier
        // failure is the one reported; an unlink failure is reported only when
        // the key was published.
        let unlinked = unlink(tempPath) == 0 ? 0 : errno
        guard filled == 0 else { throw unavailable(filled) }
        if published == EEXIST {
            if case .success(.occupied(let kind)) = lstatKind(url) {
                throw MigrationError.installKeyPathOccupied(path: url.path, kind: kind)
            }
            throw MigrationError.installKeyExists(path: url.path)
        }
        // A folder that cannot take a hard link cannot take an atomic key write.
        // There is no non-atomic fallback: the create refuses, the temp is gone
        // (unlinked above, best effort) and nothing was written at the key path.
        if linksUnsupported(published) {
            throw MigrationError.installKeyUnavailable(
                path: url.path,
                detail: InstallKeyPhrase.keyLinksUnsupported(osErrorText(code: published)))
        }
        guard published == 0 else { throw unavailable(published) }
        guard unlinked == 0 else { throw unavailable(unlinked) }
        // The new entry reaches stable storage with its directory.
        let synced = syncFolder(directory)
        guard synced == 0 else { throw unavailable(synced) }
    }

    /// 32 bytes from SystemRandomNumberGenerator, the platform CSPRNG
    /// (arc4random on Darwin, getrandom on Linux).
    static func generateInstallKey() -> Data {
        var rng = SystemRandomNumberGenerator()
        return Data((0..<installKeyByteCount).map { _ in UInt8.random(in: .min ... .max, using: &rng) })
    }
}
#endif
