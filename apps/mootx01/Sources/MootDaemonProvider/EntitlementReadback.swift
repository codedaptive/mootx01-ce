/// Reads the running process's signed identity. Injected so tests can present
/// all four ineligible classes without forging signatures.
public protocol EntitlementReadback: Sendable {
    /// The process's signing facts.
    func processIdentity() throws -> SignedProcessIdentity
}
