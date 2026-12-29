import Foundation

// MARK: - Bookmark-resolution verification

/// The production stale policy. The earlier stage's proof-only stale
/// decision does NOT transfer. This policy re-derives stale acceptance from the checks below;
/// no earlier decision is reused.
///
/// A resolution — stale or not — is accepted ONLY when ALL hold:
///   (a) the bookmark was resolved `.withoutUI` (the caller's resolution
///       site enforces the option; this function judges the outcome);
///   (b) the resolved `standardizedFileURL` byte-equals the candidate URL the
///       PROVIDER derived independently in census — never a URL from the
///       envelope;
///   (c) fd identity verification through an `O_NOFOLLOW` open: regular
///       file, owned by the effective uid, device/inode/size AND content
///       digest matching the CENSUS record (the census read is the
///       ground-truth oracle);
///   (d) the migration receipt then carries `staleAccepted` as a genuine
///       boolean, and verification refuses a flag/receipt mismatch.
///
/// Stale plus ANY mismatch is a terminal refusal: grant burnt, fresh
/// attended grant required.
public enum GrantResolutionPolicy {

    /// Verify one resolved bookmark target against the census ground truth.
    public static func verify(
        resolvedURL: URL,
        providerDerivedCandidateURL: URL,
        censusMain: CensusCandidateRecord.Main,
        bookmarkWasStale: Bool
    ) -> ResolutionVerdict {
        // (b) Path byte-equality against the provider's OWN derivation.
        guard resolvedURL.standardizedFileURL.path == providerDerivedCandidateURL.standardizedFileURL.path else {
            return .refused(.pathMismatch)
        }
        // The census must actually have a record to verify against; a
        // resolution with no census identity is unverifiable and refuses.
        guard case .present(let bytes, let device, let inode, _, let digestHex) = censusMain else {
            // With no census record, a path that no longer exists is
            // `vacated`; every other outcome is an identity mismatch.
            var status = stat()
            if lstat(resolvedURL.path, &status) != 0 && errno == ENOENT {
                return .refused(.vacated)
            }
            return .refused(.identityMismatch)
        }
        // (c) fd identity through O_NOFOLLOW; errno maps to a refusal class.
        let fd = open(resolvedURL.path, O_RDONLY | O_NOFOLLOW | O_CLOEXEC)
        guard fd >= 0 else {
            switch errno {
            case ELOOP: return .refused(.symlink)
            case ENOENT: return .refused(.vacated)
            case EPERM, EACCES: return .refused(.accessDenied)
            default: return .refused(.identityMismatch)
            }
        }
        defer { close(fd) }
        var status = stat()
        guard fstat(fd, &status) == 0,
              (status.st_mode & S_IFMT) == S_IFREG,
              status.st_uid == geteuid(),
              UInt64(status.st_dev) == device,
              UInt64(status.st_ino) == inode,
              UInt64(status.st_size) == bytes
        else {
            return .refused(.identityMismatch)
        }
        // Content digest against the census oracle — STREAMED (bounded
        // memory: this verifies a whole estate file).
        guard let digest = try? SecureFiles.streamingDigestHex(fd: fd) else {
            return .refused(.identityMismatch)
        }
        guard digest == digestHex else {
            return .refused(.identityMismatch)
        }
        return .accepted(staleAccepted: bookmarkWasStale)
    }
}
