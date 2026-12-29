/// A measurement step that failed: the message names the package and what
/// failed, and throwing it stops that package's run.
struct JudgeValidationFailure: Error, CustomStringConvertible {
    let description: String

    init(_ description: String) { self.description = description }
}
