import AriaMCPWire
import Foundation
import ServingLib

extension ResultComposer {
    // MARK: - Structured S1 output (§11.10)

    /// Build the structuredContent JSON for an S1 surface (base schema +
    /// surface extensions + capabilities object).
    static func structuredS1(
        rows: [CandidateRowData],
        control: ControlSignals
    ) -> JSONValue {
        var obj: [String: JSONValue] = [
            "results": .array(rows.map { structuredRowObject($0) }),
        ]
        if let caps = structuredCapabilities(for: control) {
            obj["capabilities"] = caps
        }
        return .object(obj)
    }

    /// Build one structured row object for a CandidateRowData.
    /// Optional fields are ABSENT (not null) when text column renders '-'.
    static func structuredRowObject(_ row: CandidateRowData) -> JSONValue {
        var obj: [String: JSONValue] = ["id": .string(row.id)]

        // Subject: absent when nil.
        if let subject = row.subject {
            obj["subject"] = .string(subject)
        }

        // Best span: absent when nil or when byte-identical to subject
        // after normalization (same dedup rule as text rendering).
        let subjNorm = row.subject.map(normalizeValue) ?? ""
        if let spanNorm = columnThreeText(row), !spanNorm.isEmpty, spanNorm != subjNorm {
            obj["bestSpan"] = .string(spanNorm)
        }

        // SSC facts raw string: absent when nil.
        if let sscFacts = row.sscFacts {
            obj["sscFacts"] = .string(sscFacts)
        }

        obj["eventTime"] = .string(row.eventTime)

        // Score: absent on S2 surfaces (score == nil).
        if let score = row.score {
            obj["score"] = .double(score)
        }

        // Room: absent when nil.
        if let room = row.room {
            obj["room"] = .string(room)
        }

        // Surface extensions: absent when nil.
        if let retrievalSource = row.retrievalSource {
            obj["retrievalSource"] = .string(retrievalSource)
        }
        if let distilled = row.distilled {
            obj["distilled"] = .string(distilled)
        }
        if let representation = row.representation {
            obj["representation"] = .string(representation)
        }
        if let tier = row.tier {
            obj["tier"] = .string(tier)
        }
        if let estateID = row.estateID {
            obj["estateID"] = .string(estateID)
        }
        if let content = row.content {
            obj["content"] = .string(content)
        }
        if let extents = row.extents {
            obj["extent"] = .array(extents.map { .string($0) })
        }
        if let exemplars = row.exemplars {
            obj["exemplars"] = .array(exemplars.map { .string($0) })
        }

        return .object(obj)
    }

    /// Build the capabilities object from ControlSignals.
    /// Each key is ABSENT when its control line does not render.
    static func structuredCapabilities(for signals: ControlSignals) -> JSONValue? {
        var caps: [String: JSONValue] = [:]

        if let disc = signals.discrimination, disc == "low" || disc == "medium" {
            caps["discrimination"] = .string(disc)
        }

        if let tc = signals.temporalCapability {
            var temporal: [String: JSONValue] = [
                "mode": .string(tc.mode),
                "source": .string(tc.source),
                "grab": .string(tc.grab),
                "from": .string(tc.from),
                "to": .string(tc.to),
            ]
            if let wd = tc.widenedDays {
                temporal["widenedDays"] = .integer(Int64(wd))
            }
            caps["temporal"] = .object(temporal)
        }

        if let stage = signals.walkStage {
            caps["walk"] = .object([
                "stage": .string(stage),
                "stoppedEarly": .bool(signals.walkStoppedEarly ?? false),
            ])
        }

        if !signals.degradedStages.isEmpty {
            caps["degraded"] = .array(signals.degradedStages.map { .string($0) })
        }

        return caps.isEmpty ? nil : .object(caps)
    }
}
