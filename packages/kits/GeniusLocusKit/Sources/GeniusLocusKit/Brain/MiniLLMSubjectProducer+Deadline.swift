// MiniLLMSubjectProducer+Deadline.swift
//
// How the Apple subject rider bounds each respond: the session factory and
// the schedule are injected, and every respond races the deadline.

#if canImport(FoundationModels)

@available(macOS 26.0, iOS 26.0, *)
extension MiniLLMSubjectProducer {

    init(deadline: Duration,
         makeSession: @escaping @Sendable () -> any SubjectModelSession,
         schedule: @escaping SubjectDeadlineSchedule) {
        self.deadline = deadline
        self.makeSession = makeSession
        self.schedule = schedule
    }

    /// `session`'s answer, or `.unavailable` when `deadline` passes first.
    func respond(_ session: any SubjectModelSession, to prompt: String) async throws -> String {
        try await SubjectRespondDeadline.respond(within: deadline, schedule: schedule) {
            try await session.respond(to: prompt)
        }
    }
}
#endif
