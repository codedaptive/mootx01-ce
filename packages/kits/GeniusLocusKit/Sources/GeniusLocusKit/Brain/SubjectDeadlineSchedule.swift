// SubjectDeadlineSchedule.swift
//
// The seam through which the Apple subject rider's deadline is scheduled;
// `SubjectRespondDeadline.dispatchSchedule` is the default.

/// Calls the closure once the duration has passed. Callback-shaped on
/// purpose: firing it must not need a cooperative-pool thread, since the
/// respond it bounds may be holding that pool.
typealias SubjectDeadlineSchedule = @Sendable (Duration, @escaping @Sendable () -> Void) -> Void
