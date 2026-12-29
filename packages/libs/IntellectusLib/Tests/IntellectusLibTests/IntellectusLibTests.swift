// IntellectusLibTests.swift
//
// swift-testing suite for IntellectusLib. This file covers:
//   §5 StatSample constructors and ts accessor
//   §6 EventKind exhaustiveness (all cases)
//   §9 StatSample equality: value equality for both variants
// and declares the serialized parent suite. The shared `CountingSink` fake is in TestSupport.swift.
// The other sections live beside it:
//   IntellectusTests.swift: §1 Gating: disabled → payload never evaluated
//   _IntellectusHolderTests.swift: §2 enabled gating, §3 fresh holder,
//     §4 thread safety, §7 performance gate
//   RecentWindowSinkTests.swift: §8 RecentWindowSink

import Foundation
import Testing
@testable import IntellectusLib

// MARK: - Process-global Intellectus suites

/// §1 and §8 install sinks and flip the enable gate on the PROCESS-GLOBAL
/// `Intellectus`. They cannot run concurrently with each other: one suite's
/// teardown (`install(sink: NoOpSink.shared)` + `setEnabled(false)`) lands
/// between the other's `report` and its assertion, so the sample is delivered
/// to the wrong sink and the window reads empty.
///
/// `.serialized` on each suite individually is NOT sufficient — that orders
/// tests within a suite, not between sibling suites. One serialized parent
/// containing both is what serialises them against each other.
///
/// The parent is declared here; §1 and §8 join it through extensions in
/// IntellectusTests.swift and RecentWindowSinkTests.swift.
///
/// §2, §4 and §7 (in _IntellectusHolderTests.swift) are deliberately NOT
/// nested here: they drive a local `_IntellectusHolder()` and touch no
/// global state, so they stay parallel.
@Suite("Process-global Intellectus", .serialized)
struct ProcessGlobalIntellectusTests {
}

// MARK: - §5 StatSample accessors

@Suite("§5 StatSample")
struct StatSampleTests {

    @Test("metric ts accessor returns correct value")
    func metricTsAccessor() {
        let s = StatSample.metric(
            name: "ts.test", value: 0.0, tags: [:], ts: 999.0)
        #expect(s.ts == 999.0)
    }

    @Test("event ts accessor returns correct value")
    func eventTsAccessor() {
        let s = StatSample.event(
            kind: .think, nounType: 0, rowID: "x", estate: "e", ts: 42.0)
        #expect(s.ts == 42.0)
    }

    @Test("metric with empty tags is valid")
    func metricEmptyTags() {
        let s = StatSample.metric(
            name: "empty.tags", value: 0.0, tags: [:], ts: 0.0)
        if case let .metric(_, _, tags, _) = s {
            #expect(tags.isEmpty)
        } else {
            Issue.record("expected .metric")
        }
    }

    @Test("metric with populated tags is valid")
    func metricPopulatedTags() {
        let s = StatSample.metric(
            name: "tagged",
            value: 1.0,
            tags: ["a": "1", "b": "2"],
            ts: 0.0
        )
        if case let .metric(_, _, tags, _) = s {
            #expect(tags.count == 2)
            #expect(tags["a"] == "1")
            #expect(tags["b"] == "2")
        } else {
            Issue.record("expected .metric")
        }
    }
}

// MARK: - §6 EventKind exhaustiveness

@Suite("§6 EventKind")
struct EventKindTests {

    @Test("EventKind has exactly two cases: capture and think")
    func eventKindCaseCount() {
        // allCases lists every case; the count assertion fails if a case is added.
        #expect(EventKind.allCases.count == 2)
    }

    @Test("EventKind raw values match spec strings")
    func eventKindRawValues() {
        #expect(EventKind.capture.rawValue == "capture")
        #expect(EventKind.think.rawValue == "think")
    }

    @Test("EventKind cases compare equal to themselves and unequal to each other")
    func eventKindEquality() {
        #expect(EventKind.capture == EventKind.capture)
        #expect(EventKind.think == EventKind.think)
        #expect(EventKind.capture != EventKind.think)
    }
}

// MARK: - §9 StatSample equality

/// Value-equality vectors for `StatSample` (SPEC § 7, StatSample value-equality rows).
///
/// Both variants must compare by content: two samples of the same case with
/// identical payloads are equal, and a sample that differs in any single field
/// is not. Every vector below varies exactly one field against a baseline, so
/// a failure names the field whose comparison was ignored. No vector uses NaN,
/// because NaN is unequal to itself under IEEE 754 and would make a `==`
/// assertion on the `value` field meaningless.
@Suite("StatSample equality")
struct StatSampleEqualityTests {

    // MARK: Metric variant

    @Test("metric: identical fields compare equal")
    func metricIdenticalIsEqual() {
        let a = StatSample.metric(name: "a.b", value: 1.5, tags: ["k": "v"], ts: 10)
        let b = StatSample.metric(name: "a.b", value: 1.5, tags: ["k": "v"], ts: 10)
        #expect(a == b)
    }

    @Test("metric: differing only in value compares unequal")
    func metricDifferentValueIsNotEqual() {
        let a = StatSample.metric(name: "a.b", value: 1.5, tags: ["k": "v"], ts: 10)
        let b = StatSample.metric(name: "a.b", value: 2.5, tags: ["k": "v"], ts: 10)
        #expect(a != b)
    }

    @Test("metric: differing only in tag value compares unequal")
    func metricDifferentTagValueIsNotEqual() {
        let a = StatSample.metric(name: "a.b", value: 1.5, tags: ["k": "v"], ts: 10)
        let b = StatSample.metric(name: "a.b", value: 1.5, tags: ["k": "w"], ts: 10)
        #expect(a != b)
    }

    @Test("metric: same tag pairs inserted in a different order compare equal")
    func metricTagInsertionOrderIsIrrelevant() {
        // Build the same two pairs through two insertion orders, so the
        // dictionaries are constructed differently but hold identical content.
        var tagsAB: [String: String] = [:]
        tagsAB["a"] = "1"
        tagsAB["b"] = "2"
        var tagsBA: [String: String] = [:]
        tagsBA["b"] = "2"
        tagsBA["a"] = "1"
        let a = StatSample.metric(name: "a.b", value: 1.5, tags: tagsAB, ts: 10)
        let b = StatSample.metric(name: "a.b", value: 1.5, tags: tagsBA, ts: 10)
        #expect(a == b)
    }

    @Test("metric: differing only in name compares unequal")
    func metricDifferentNameIsNotEqual() {
        let a = StatSample.metric(name: "a.b", value: 1.5, tags: ["k": "v"], ts: 10)
        let b = StatSample.metric(name: "a.c", value: 1.5, tags: ["k": "v"], ts: 10)
        #expect(a != b)
    }

    @Test("metric: differing only in ts compares unequal")
    func metricDifferentTsIsNotEqual() {
        let a = StatSample.metric(name: "a.b", value: 1.5, tags: ["k": "v"], ts: 10)
        let b = StatSample.metric(name: "a.b", value: 1.5, tags: ["k": "v"], ts: 11)
        #expect(a != b)
    }

    // MARK: Event variant

    @Test("event: identical fields compare equal")
    func eventIdenticalIsEqual() {
        let a = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-1", estate: "est", ts: 10)
        let b = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-1", estate: "est", ts: 10)
        #expect(a == b)
    }

    @Test("event: differing only in kind compares unequal")
    func eventDifferentKindIsNotEqual() {
        let a = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-1", estate: "est", ts: 10)
        let b = StatSample.event(
            kind: .think, nounType: 3, rowID: "row-1", estate: "est", ts: 10)
        #expect(a != b)
    }

    @Test("event: differing only in nounType compares unequal")
    func eventDifferentNounTypeIsNotEqual() {
        let a = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-1", estate: "est", ts: 10)
        let b = StatSample.event(
            kind: .capture, nounType: 4, rowID: "row-1", estate: "est", ts: 10)
        #expect(a != b)
    }

    @Test("event: differing only in rowID compares unequal")
    func eventDifferentRowIDIsNotEqual() {
        let a = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-1", estate: "est", ts: 10)
        let b = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-2", estate: "est", ts: 10)
        #expect(a != b)
    }

    @Test("event: differing only in estate compares unequal")
    func eventDifferentEstateIsNotEqual() {
        let a = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-1", estate: "est", ts: 10)
        let b = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-1", estate: "est-2", ts: 10)
        #expect(a != b)
    }

    @Test("event: differing only in ts compares unequal")
    func eventDifferentTsIsNotEqual() {
        let a = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-1", estate: "est", ts: 10)
        let b = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-1", estate: "est", ts: 11)
        #expect(a != b)
    }

    // MARK: Cross-variant

    @Test("metric and event with the same ts compare unequal")
    func metricAndEventAreNotEqual() {
        // Same ts on both sides, so only the case tag separates them.
        let m = StatSample.metric(name: "a.b", value: 1.5, tags: ["k": "v"], ts: 10)
        let e = StatSample.event(
            kind: .capture, nounType: 3, rowID: "row-1", estate: "est", ts: 10)
        #expect(m != e)
    }
}
