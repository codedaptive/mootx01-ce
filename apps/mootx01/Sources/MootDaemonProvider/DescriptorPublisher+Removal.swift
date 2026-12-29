import Foundation

extension DescriptorPublisher {

    /// Remove the published record ONLY when it is this provider's own:
    /// same instance UUID AND same descriptor generation.
    ///
    /// A mismatching, undecodable, or foreign record is LEFT IN PLACE and
    /// reported — never unlinked (shutdown removes only its own
    /// matching instance/generation descriptor, never blind unlink).
    ///
    /// Schema-2 records cannot be decoded by the schema-3 decoder, so they are
    /// treated as foreign (leftForeign): the schema-2 descriptor is left in place
    /// and a schema-3 provider cannot remove it.
    public func removeOwnDescriptor(
        instanceIdentifier: UUID,
        descriptorGeneration: UInt64
    ) throws -> DescriptorRemovalOutcome {
        // Read through a validated O_NOFOLLOW descriptor, never a path-based
        // convenience read: a symlinked or aliased record must not be READ as
        // if it were the published descriptor — and anything the hygiene
        // matrix refuses is by definition not this provider's own record, so
        // it is left in place.
        let data: Data
        do {
            guard let fd = try SecureFiles.openValidatedIfExists(descriptorFile, flags: O_RDONLY) else {
                return .absent
            }
            defer { close(fd) }
            data = Data(try SecureFiles.readAll(fd: fd))
        } catch DaemonProviderError.hygieneViolation {
            return .leftForeign
        }
        // decode returns a tuple (descriptor, vector); only the descriptor's
        // instanceIdentifier and descriptorGeneration are checked for ownership.
        guard let (current, _) = Self.decode(data),
              current.instanceIdentifier == instanceIdentifier,
              current.descriptorGeneration == descriptorGeneration
        else {
            return .leftForeign
        }
        guard unlink(descriptorFile.path) == 0 else {
            throw DaemonProviderError.hygieneViolation(.unopenable)
        }
        return .removedOwn
    }
}
