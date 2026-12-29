import GeniusLocusKit

enum AriaV2ChestDiversity {
    @TaskLocal static var call: AriaV2ChestDiversityCall?

    /// The override for the current call, `nil` when none was given.
    static var value: Bool? { get async { await call?.value } }
}
