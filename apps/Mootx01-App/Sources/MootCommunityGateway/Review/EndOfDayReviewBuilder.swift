import Foundation

// MARK: - EndOfDayReviewBuilder

/// What changed, what was decided, what wants attention: the day's recall, the
/// facts whose events fall today, and the lexical odd-ones-out.
public struct EndOfDayReviewBuilder: ReviewBuilder {
    public let kind = ReviewKind.endOfDay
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
        let changes = await section(
            id: "changes", title: "review.section.changes",
            surface: .memorySearch, arguments: recallArguments, reader: reader,
            parseResponse: ReviewLineParsing.drawers)
        // Decisions = KG facts, windowed server-side before the row cap.
        // Clip event_time to the exact window because rounded bounds can overshoot.
        let decisions = await section(
            id: "decisions", title: "review.section.decisions",
            surface: .factSearch, arguments: factArguments(window: window), reader: reader,
            keep: withinWindow(window),
            keepDescription: "filed inside the review window",
            parseResponse: ReviewLineParsing.facts)
        let attention = await section(
            id: "attention", title: "review.section.attention",
            surface: .cohesion, arguments: cohesionArguments, reader: reader,
            parseResponse: ReviewLineParsing.cohesionOutliers)
        return ReviewReport(
            kind: kind, generatedAt: now, window: window,
            sections: [changes, decisions, attention])
    }
}
