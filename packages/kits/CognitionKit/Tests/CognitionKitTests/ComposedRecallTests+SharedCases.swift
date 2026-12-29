// ComposedRecallTests+SharedCases.swift
//
// ComposedRecallTests: every shared executor case over the seeded estates, and
// the refused configurations.

import Foundation
import Testing
@testable import LocusKit
@testable import CognitionKit
@testable import GeniusLocusKit

extension ComposedRecallTests {

    /// The caller's instant every case runs its GLK reads at: four days past
    /// the fixture's base time, after its latest event (offset 259 800 s).
    fileprivate static let readOffset = 345_600

    // Executes each configuration, one parallel case per shared fixture case,
    // over the full drawer, fact, tunnel and span fixture.
    // slow: end-to-end product validation (live estate, FDC build)
    @Test("every shared case: units, revisions, bodies, cuts, score columns, trace",
          arguments: try Cases.load().cases)
    fileprivate func sharedCases(_ c: Cases.Case) async throws {
        let s = try await (c.span ? Self.withSpan : Self.withoutSpan).value
        let request = ComposedRecallRequest(
            config: c.config, filter: filter(c.filter, s.fixture), asOf: c.as_of.map(s.fixture.time),
            now: s.fixture.time(Self.readOffset))
        let result = try await ComposedRecall().run(input: request, estate: s.handle, kit: s.kit)
        let units = result.units.map { $0.unit.members.map { s.fixture.key($0.id) } }
        #expect(units == c.expected.units, "\(c.name): units \(units)")
        #expect(result.units.map(\.unit.replacedBy) == c.expected.replaced_by, "\(c.name): replacedBy")
        #expect(result.units.map { $0.bodies.map { s.fixture.key($0.id) } } == c.expected.bodies,
                "\(c.name): bodies")
        #expect(result.units.map { $0.cutMemberID.map(s.fixture.key) } == c.expected.cut, "\(c.name): cut")
        #expect(result.units.map(\.unit.scores) == c.expected.scores,
                "\(c.name): scores \(result.units.map(\.unit.scores))")
        #expect(result.absentSignals == c.expected.absent, "\(c.name): absent")
        #expect(result.withheld == c.expected.withheld, "\(c.name): withheld")
        let trace = Cases.Trace(
            gathered: result.trace.gathered, bounded: result.trace.bounded, units: result.trace.units,
            afterThreshold: result.trace.afterThreshold, picked: result.trace.picked)
        #expect(trace == c.expected.trace, "\(c.name): trace \(trace)")
        for body in result.units.flatMap(\.bodies) {
            #expect(body.content == s.fixture.drawer(s.fixture.key(body.id)).content, "\(c.name): body")
        }
        // Every returned member is the anchor person's unless the case
        // gathers both profiles.
        if !c.name.hasPrefix("union") {
            #expect(result.units.allSatisfy { $0.unit.members.allSatisfy { $0.wing == "alice" } }, "\(c.name)")
        }
    }

    // The validation refusals are thrown before any estate read, so they run
    // on an unopened kit. The missing-source refusal is thrown at the threshold,
    // after GLK's span scoring reports the column absent because the estate has
    // no span source registered, so it needs the unregistered estate.
    // slow: end-to-end product validation (live estate, FDC build)
    @Test("refused configurations name the parameter and the reason")
    func refusals() async throws {
        let shared = try Cases.load()
        let fixture = try EstateFixture.load()
        let unopened = GeniusLocusKit()
        for r in shared.refusals {
            let request = ComposedRecallRequest(
                config: r.config, filter: .currentlyBelieve, asOf: r.as_of.map(fixture.time),
                now: fixture.time(Self.readOffset))
            await #expect(throws: RecipeError.invalidConfiguration(parameter: r.parameter, reason: r.reason),
                          "\(r.name)") {
                _ = try await ComposedRecall().run(input: request, estate: makeTestHandle(), kit: unopened)
            }
        }
        let unregistered = try await Self.withoutSpan.value
        let r = shared.absent_refusal
        let request = ComposedRecallRequest(
            config: r.config, filter: .currentlyBelieve, asOf: nil, now: unregistered.fixture.time(Self.readOffset))
        await #expect(throws: RecipeError.invalidConfiguration(parameter: r.parameter, reason: r.reason), "\(r.name)") {
            _ = try await ComposedRecall().run(input: request, estate: unregistered.handle, kit: unregistered.kit)
        }
    }
}
