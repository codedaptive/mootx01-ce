// S241ProposalFilingTests+InvalidContent.swift: the invalidContent (empty identity, unsupported clock) tests of S241ProposalFilingTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension S241ProposalFilingTests {

    /// Empty replay or renewal identity is a caller error: invalidContent, no write, not stale.
    /// A malformed second request rolls back the valid first request's creation too.
    @Test(arguments: Backend.allCases)
    func legacy_empty_identity_is_invalid_content(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        let good = try S241Fixture.request(pair)
        for bad in [S241Fixture.with(good, replay: ""), S241Fixture.with(good, renewal: "")] {
            do {
                _ = try await pair.store.fileAtomicConflictProposal(bad, now: S241Fixture.filedNow)
                Issue.record("\(backend): an empty identity must throw invalidContent")
            } catch LocusKitError.invalidContent(_) {
                // Expected: a caller error, not a stale proposal.
            } catch {
                Issue.record("\(backend): expected invalidContent, got \(error)")
            }
        }
        #expect(try await S241Fixture.contradicts(pair.store).isEmpty, "\(backend): an invalid request writes nothing")

        for variant in ["replay", "renewal"] {
            let pair = try await S241Fixture.pair(backend)
            let valid = try S241Fixture.request(pair)
            let invalid = variant == "replay"
                ? S241Fixture.with(valid, replay: "")
                : S241Fixture.with(valid, renewal: "")
            do {
                _ = try await pair.store.fileAtomicConflictProposals([valid, invalid], now: S241Fixture.filedNow)
                Issue.record("\(backend): an empty \(variant) identity in the second request must throw invalidContent")
            } catch LocusKitError.invalidContent(_) {
                // Expected: the caller's error rolls back the whole batch.
            } catch {
                Issue.record("\(backend): empty \(variant) identity: expected invalidContent, got \(error)")
            }
            #expect(try await S241Fixture.contradicts(pair.store).isEmpty,
                    "\(backend): empty \(variant) identity: the valid first request's insert does not survive")
        }
    }

    /// An unsupported timestamp is invalidContent for the single and the batch filer alike.
    /// The first and last supported milliseconds file unchanged; one millisecond beyond either end writes nothing.
    @Test(arguments: Backend.allCases)
    func legacy_unsupported_timestamp_is_invalid_content(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        let good = try S241Fixture.request(pair)
        for when in [Date(timeIntervalSince1970: 300_000_000_000), Date(timeIntervalSince1970: .nan)] {
            do {
                _ = try await pair.store.fileAtomicConflictProposal(good, now: when)
                Issue.record("\(backend): an unsupported now must throw invalidContent")
            } catch LocusKitError.invalidContent(_) {
                // Expected.
            } catch {
                Issue.record("\(backend): expected invalidContent, got \(error)")
            }
            do {
                _ = try await pair.store.fileAtomicConflictProposals([good], now: when)
                Issue.record("\(backend): an unsupported batch now must throw invalidContent")
            } catch LocusKitError.invalidContent(_) {
                // Expected.
            } catch {
                Issue.record("\(backend): expected invalidContent for the batch, got \(error)")
            }
        }
        #expect(try await S241Fixture.contradicts(pair.store).isEmpty, "\(backend): an unsupported clock writes nothing")

        let first = ISO8601.minRoundTripMilliseconds
        let last = ISO8601.maxRoundTripMilliseconds
        for ms in [first, last] {
            let pair = try await S241Fixture.pair(backend)
            let answer = try await pair.store.fileAtomicConflictProposal(
                try S241Fixture.request(pair), now: ISO8601.date(epochMilliseconds: ms))
            let created = try #require(S241Fixture.tunnel(answer), "\(backend) ms \(ms): a supported now files")
            #expect(ISO8601.epochMilliseconds(from: created.filedAt) == ms, "\(backend) ms \(ms): filedAt keeps the value")
        }
        for ms in [first - 1, last + 1] {
            let pair = try await S241Fixture.pair(backend)
            let good = try S241Fixture.request(pair)
            do {
                _ = try await pair.store.fileAtomicConflictProposal(good, now: ISO8601.date(epochMilliseconds: ms))
                Issue.record("\(backend) ms \(ms): an unsupported now must throw invalidContent")
            } catch LocusKitError.invalidContent(_) {
                // Expected.
            } catch {
                Issue.record("\(backend) ms \(ms): expected invalidContent, got \(error)")
            }
            #expect(try await S241Fixture.contradicts(pair.store).isEmpty, "\(backend) ms \(ms): nothing is written")
        }
    }
}
