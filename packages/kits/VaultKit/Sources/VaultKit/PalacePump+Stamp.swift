import SubstrateTypes

extension PalacePump {
    /// The next checkpoint-job stamp, with the generator's refusal raised as
    /// ``PalacePumpError/counterExhausted(_:)``.
    static func stamp(_ generator: inout HLCGenerator, now: Int64) throws -> HLC {
        do {
            return try generator.send(now: now)
        } catch let error as HLCError {
            throw PalacePumpError.counterExhausted(error)
        }
    }
}
