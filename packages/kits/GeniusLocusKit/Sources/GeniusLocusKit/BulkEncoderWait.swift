package enum BulkEncoderWait {
    enum Outcome: Sendable {
        case finished(BulkSpanEncoderLoad)
        case cancelled
    }

    static func outcome(of task: Task<BulkSpanEncoderLoad, Never>) async -> Outcome {
        let (outcomes, resolve) = AsyncStream<Outcome>.makeStream(bufferingPolicy: .bufferingOldest(1))
        Task { resolve.yield(.finished(await task.value)) }
        for await outcome in outcomes { return outcome }
        return .cancelled
    }
}
