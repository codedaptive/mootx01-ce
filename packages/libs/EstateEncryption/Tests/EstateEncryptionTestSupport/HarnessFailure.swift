/// Thrown when a test cannot run the binary. The description is the message a caller sees.
/// Internal to the support target on purpose: only convertBinary.swift and runConvert.swift in this target use it.
struct HarnessFailure: Error, CustomStringConvertible {
    let description: String
}
