extension ModelPackageDescriptor {
    public init(from decoder: Decoder) throws {
        let wire = try Wire(from: decoder)
        guard decoder.userInfo[.skipsIdentityRefusal] as? Bool == true
                || (Self.isASCII(wire.supportedTaskKinds) && Self.isASCII(wire.languages)) else {
            throw RuntimeFailure.unsupportedPackage
        }
        try wire.requireNonNegativeLimits(decoder)
        self = wire.descriptor
    }
}
