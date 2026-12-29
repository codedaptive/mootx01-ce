// FactReviewListPayload.swift
//
// The body of `GET /api/lane/facts` (MOOT_MGR_SPEC §17, feature 13), read from
// a `moot_fact_search` result with `filter: provisional`. Only the fields below
// pass through; the tool's reply text and every other key are dropped.

import Foundation

/// The provisional facts awaiting review, and whether the list is known to be
/// whole.
struct FactReviewListPayload: Encodable, Equatable {
    let facts: [Fact]
    let complete: Bool

    /// One provisional fact.
    struct Fact: Encodable, Equatable {
        let factId: String
        let subject: String
        let predicate: String
        let object: String
        let eventTime: String
        let sourceMemoryId: String?
        let evidenceQuote: String?
    }

    /// Nil unless `data`'s `facts` is an array of facts, each with `fact_id`,
    /// `subject`, `predicate`, `object` and `event_time` as strings and
    /// `provisional` as a boolean. Facts not provisional are left out.
    /// `complete` is `enumerationComplete` when the data carries it; otherwise
    /// it is true only when the daemon sent fewer facts than
    /// `FactReviewListArguments.limit` (counted before the provisional filter),
    /// since a list that reaches the limit may have been cut.
    init?(data: Data, reply: String) {
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        guard let wire = try? decoder.decode(Wire.self, from: data) else { return nil }
        facts = wire.facts.filter(\.provisional).map {
            Fact(factId: $0.factId, subject: $0.subject, predicate: $0.predicate, object: $0.object,
                 eventTime: $0.eventTime, sourceMemoryId: $0.sourceMemoryId, evidenceQuote: $0.evidenceQuote)
        }
        complete = wire.enumerationComplete ?? (wire.facts.count < FactReviewListArguments.limit)
    }

    private struct Wire: Decodable {
        struct Fact: Decodable {
            let factId: String
            let subject: String
            let predicate: String
            let object: String
            let eventTime: String
            let provisional: Bool
            let sourceMemoryId: String?
            let evidenceQuote: String?
        }
        let facts: [Fact]
        let enumerationComplete: Bool?
    }
}
