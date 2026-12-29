import Foundation

// MARK: - ReviewBuilderFactory

/// The builder for a given review, so callers switch on `ReviewKind` in one
/// place only.
public enum ReviewBuilderFactory {
    public static func builder(
        for kind: ReviewKind,
        configuration: ReviewConfiguration = ReviewConfiguration(),
        schedule: ReviewSchedule = ReviewSchedule()
    ) -> any ReviewBuilder {
        switch kind {
        case .dashboard:
            return DashboardReviewBuilder(configuration: configuration, schedule: schedule)
        case .morning:
            return MorningReviewBuilder(configuration: configuration, schedule: schedule)
        case .endOfDay:
            return EndOfDayReviewBuilder(configuration: configuration, schedule: schedule)
        case .weekly:
            return WeeklyReviewBuilder(configuration: configuration, schedule: schedule)
        }
    }
}
