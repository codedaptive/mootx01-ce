import Foundation

// MARK: - MorningReviewBuilder

/// Today's context plus what is still open: the journal since yesterday, a
/// recall of recent work, and the contradiction findings still awaiting a call.
public struct MorningReviewBuilder: ReviewBuilder {
    public let kind = ReviewKind.morning
    public let configuration: ReviewConfiguration
    public let schedule: ReviewSchedule

    public init(
        configuration: ReviewConfiguration = ReviewConfiguration(),
        schedule: ReviewSchedule = ReviewSchedule()
    ) {
        self.configuration = configuration
        self.schedule = schedule
    }

    public func build(now: Date, reader: any ReviewSurfaceReading) async -> ReviewReport {
        let window = schedule.window(for: kind, now: now)
        let journal = await section(
            id: "journal", title: "review.section.journal",
            surface: .journal, arguments: journalArguments, reader: reader,
            keep: withinWindow(window),
            keepDescription: "filed inside the review window",
            parseResponse: { response, context in
                ReviewLineParsing.journal(response, context, agent: configuration.journalAgent)
            })
        let context = await section(
            id: "context", title: "review.section.context",
            surface: .memorySearch, arguments: recallArguments, reader: reader,
            parseResponse: ReviewLineParsing.drawers)
        // Open work = the hunter's PROPOSED contradiction edges: findings that
        // need a human accept/reject (moot_review_tunnel), not settled history.
        let openWork = await section(
            id: "open-work", title: "review.section.openWork",
            surface: .contradiction, arguments: contradictionArguments, reader: reader,
            keep: { $0.status == .proposed },
            keepDescription: "awaiting review",
            parseResponse: ReviewLineParsing.contradictionTunnels)
        return ReviewReport(
            kind: kind, generatedAt: now, window: window,
            sections: [journal, context, openWork])
    }
}
