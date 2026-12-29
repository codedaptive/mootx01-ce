// SubSpanBudget.swift
//
// The work bound of one sub-span scoring call (`SubSpanScoring.score`).

import Foundation

// MARK: - SubSpanBudget

/// The work bound of one scoring call.
///
/// Without a bound the cost of a call is the sum of every candidate's window
/// count, and a candidate's window count grows with its content: a client that
/// can file large records and issue ordinary searches could force hundreds of
/// thousands of synchronous embedding calls per query while the caller holds
/// the estate coordinator lock. The two limits make the cost of a call a
/// constant of the build, not of the estate.
public struct SubSpanBudget: Sendable, Equatable {
    /// Bytes of a record's dense text the segmenter reads. The cut lands on the
    /// last scalar boundary at or below the cap, so a window never straddles a
    /// partial scalar.
    public var maxRecordBytes: Int
    /// Aggregate sub-span `embedFloat` calls one scoring call may make. The
    /// query embedding is not counted.
    public var maxWindows: Int

    public init(maxRecordBytes: Int, maxWindows: Int) {
        self.maxRecordBytes = maxRecordBytes
        self.maxWindows = maxWindows
    }

    /// 16 KiB per record: covers about nine in ten drawers of a conversation
    /// estate whole (the LME-S aggregate's p90 body is 17 KB) and bounds one
    /// record at about 110 windows under the default 32/8 window.
    public static let defaultMaxRecordBytes = 16_384
    /// 1,024 windows per query: about 1 MB of text through the provider,
    /// roughly a dozen full-cap records, which keeps a query on a small
    /// on-device encoder inside a few seconds under the coordinator lock.
    public static let defaultMaxWindows = 1_024
    /// The default budget.
    public static let `default` = SubSpanBudget(
        maxRecordBytes: defaultMaxRecordBytes, maxWindows: defaultMaxWindows)
}
