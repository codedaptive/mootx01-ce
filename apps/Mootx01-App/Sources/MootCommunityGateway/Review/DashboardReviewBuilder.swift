import Foundation

// MARK: - DashboardReviewBuilder

/// The estate as it stands: what has momentum, what holds the graph together,
/// what conflicts. No time window — the dashboard is a "right now" surface.
public struct DashboardReviewBuilder: ReviewBuilder {
    public let kind = ReviewKind.dashboard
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
        // Sequential, not concurrent: the reader is one actor-backed transport
        // and a review is not latency-critical. Sequential order also makes the
        // recorded call sequence deterministic, which the tests assert.
        let momentum = await section(
            id: "momentum", title: "review.section.momentum",
            surface: .themeWeather, arguments: themeWeatherArguments, reader: reader,
            parseResponse: ReviewLineParsing.themeWeather)
        let keystones = await section(
            id: "keystones", title: "review.section.keystones",
            surface: .keystones, arguments: keystoneArguments, reader: reader,
            parseResponse: ReviewLineParsing.keystones)
        let conflicts = await section(
            id: "conflicts", title: "review.section.conflicts",
            surface: .contradiction, arguments: contradictionArguments, reader: reader,
            parseResponse: ReviewLineParsing.contradictionTunnels)
        return ReviewReport(
            kind: kind, generatedAt: now, window: window,
            sections: [momentum, keystones, conflicts])
    }
}
