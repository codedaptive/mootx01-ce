import Testing

extension Trait where Self == QuietOutput {
    static var quietOutput: Self { Self() }
}
