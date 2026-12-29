import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import Testing

extension P09FactQualificationTests {
    @Test func combinedSuccessDoesNotRegenerate() async throws {
        let calls = P09GroupPrompts()
        let provider = TinyFactTemplateAdapter(spec: groupingSpec) { prompt, _ in
            await calls.append(prompt)
            return try Self.groupOutput(prompt, allowCombined: true)
        }
        let result = try await provider.extractShaped(groupedRequest())
        #expect(await calls.values().count == 1)
        #expect(result.coverage.complete && result.canonicalCandidates.count == 2)
    }
    @Test func catalogGroupsKeepWorkRelationsTogetherAndPreserveEverySourceByte() async throws {
        let r = groupedRequest()
        let calls = P09GroupPrompts()
        let provider = TinyFactTemplateAdapter(spec: groupingSpec) { prompt, budget in
            #expect(budget == r.workBudget)
            await calls.append(prompt)
            return try Self.groupOutput(prompt)
        }
        let result = try await provider.extractShaped(r)
        let prompts = await calls.values()
        #expect(prompts.count == FactShapeCatalog.shapes.count + 1)
        #expect(try Self.templateKeys(prompts[0]).count == FactShapeCatalog.shapes.flatMap(\.predicates).count)
        var keys: [String] = []
        for prompt in prompts.dropFirst() {
            let group = try Self.templateKeys(prompt)
            #expect((1...3).contains(group.count))
            #expect(prompt.contains("### Text:\nLanguage: en\n" + r.request.sourceText + "\n\n<|output|>"))
            if group.contains("employment") { #expect(group == Set(["employment", "occupations", "skills"])) }
            keys.append(contentsOf: group)
        }
        #expect(keys.count == Set(keys).count)
        #expect(keys.count == FactShapeCatalog.shapes.flatMap(\.predicates).count)
        #expect(result.canonicalCandidates.count == 2)
        #expect(result.canonicalCandidates.contains { $0.candidate.predicate == "works_at" && $0.candidate.object == "Acme" })
        #expect(result.coverage.complete)
        #expect(Set(result.coverage.coveredSpansByShape.keys) == Set(FactShapeCatalog.shapes.map(\.id)))
        #expect(result.coverage.coveredSpansByShape.values.allSatisfy { $0 == r.request.eligibleSourceSpans })
    }

    @Test func completedGroupsPreserveResultsAndOmissionDiagnostics() async throws {
        let r = groupedRequest()
        let rejected = TinyFactTemplateAdapter(spec: groupingSpec) { prompt, _ in
            try Self.groupOutput(prompt, invalidOccupation: true)
        }
        let result = try await rejected.extractShaped(r)
        #expect(result.canonicalCandidates.count == 2)
        #expect(result.outcome == .completeWithResults)
        #expect(result.coverage.complete)
        #expect(result.rejectedReasons.contains("unvalidated_source_clause"))
        let omitted = TinyFactTemplateAdapter(spec: groupingSpec) { prompt, _ in
            try Self.groupOutput(prompt, omitPreferences: true)
        }
        let incomplete = try await omitted.extractShaped(r)
        #expect(incomplete.rejectedReasons.contains("missing_relation:prefers"))
        #expect(incomplete.outcome == .completeWithResults)
        #expect(incomplete.canonicalCandidates.count == 2)
        #expect(incomplete.coverage.complete)
        #expect(incomplete.coverage.coveredSpansByShape["preference"] == r.request.eligibleSourceSpans)
        let failedLater = TinyFactTemplateAdapter(spec: groupingSpec) { prompt, _ in
            if try Self.templateKeys(prompt).contains("employment") { throw FactExtractionError.needsSubdivision("fixture output budget") }
            return try Self.groupOutput(prompt)
        }
        do {
            _ = try await failedLater.extractShaped(r)
            Issue.record("A later exhausted group must not return the earlier accepted birthday")
        } catch let error as FactExtractionError {
            guard case .needsSubdivision = error else { Issue.record("Wrong later-group error: \(error)"); return }
        }
    }

    @Test func groupsShareOneFactBudgetAndDeadline() async throws {
        let provider = TinyFactTemplateAdapter(spec: groupingSpec) { prompt, _ in try Self.groupOutput(prompt) }
        do {
            _ = try await provider.extractShaped(groupedRequest(maximumFacts: 1))
            Issue.record("Separate groups must not multiply the source fact budget")
        } catch let error as FactExtractionError {
            guard case .needsSubdivision = error else { Issue.record("Wrong aggregate budget error: \(error)"); return }
        }
        let calls = P09GroupPrompts()
        let expired = TinyFactTemplateAdapter(spec: groupingSpec) { prompt, _ in
            await calls.append(prompt); return try Self.groupOutput(prompt)
        }
        do {
            _ = try await expired.extractShaped(groupedRequest(deadline: 0))
            Issue.record("Expired grouped work must not generate")
        } catch let error as FactExtractionError {
            guard case .timedOut = error else { Issue.record("Wrong deadline error: \(error)"); return }
        }
        #expect(await calls.values().isEmpty)
    }
}

extension P09FactQualificationTests {
    @Test func nativeAbsenceSentinelsPreserveCompleteResults() async throws {
        let original = groupedRequest()
        let r = ShapedFactRequest(request: original.request, sourceRevision: original.sourceRevision,
            shapeIDs: ["birthday"], workBudget: original.workBudget)
        let modelSpec = groupingSpec
        let valid = #"{"person":"Jack","date":"June 20"}"#
        for absent in [#"{"person":"","date":""}"#] {
            for includeValid in [false, true] {
                let rows = includeValid ? valid + "," + absent : absent
                let raw = "{\"birthdays\":[" + rows + "]}"
                let provider = TinyFactTemplateAdapter(spec: modelSpec) { _, _ in raw }
                let result = try await provider.extractShaped(r)
                #expect(result.canonicalCandidates.count == (includeValid ? 1 : 0))
                #expect(result.outcome == (includeValid ? .completeWithResults : .completeEmpty))
                #expect(result.coverage.complete && result.rejectedReasons.isEmpty)
                #expect(result.coverage.coveredSpansByShape["birthday"] == r.request.eligibleSourceSpans)
                if includeValid {
                    #expect(result.canonicalCandidates.first?.candidate.subject == "Jack")
                    #expect(result.canonicalCandidates.first?.candidate.object == "June 20")
                }
            }
        }
    }

    @Test func nativePartialAndWrongTypeRowsRemainRejected() async throws {
        let original = groupedRequest()
        let r = ShapedFactRequest(request: original.request, sourceRevision: original.sourceRevision,
            shapeIDs: ["birthday"], workBudget: original.workBudget)
        let modelSpec = groupingSpec
        let valid = #"{"person":"Jack","date":"June 20"}"#
        for invalid in [#"{"person":"Jack","date":""}"#,
                        #"{"person":"","date":"June 20"}"#,
                        #"{"person":"Jack","date":null}"#,
                        #"{"person":null,"date":"June 20"}"#,
                        #"{"person":false,"date":""}"#,
                        #"{"person":"","date":0}"#,
                        #"{"person":[],"date":""}"#,
                        #"{"person":"","date":{}}"#,
                        #"{"person":" ","date":" "}"#,
                        #"{"person":"verbatim-string","date":"verbatim-string"}"#,
                        #"{"person":null,"date":null}"#,
                        #"{"person":"","date":null}"#,
                        #"{"person":null,"date":""}"#] {
            for includeValid in [false, true] {
                let rows = includeValid ? valid + "," + invalid : invalid
                let raw = "{\"birthdays\":[" + rows + "]}"
                let provider = TinyFactTemplateAdapter(spec: modelSpec) { _, _ in raw }
                let result = try await provider.extractShaped(r)
                #expect(result.canonicalCandidates.count == (includeValid ? 1 : 0))
                #expect(result.outcome == (includeValid ? .completeWithResults : .rejected))
                #expect(result.coverage.complete && !result.rejectedReasons.isEmpty)
                #expect(result.coverage.coveredSpansByShape["birthday"] == r.request.eligibleSourceSpans)
                if includeValid {
                    #expect(result.canonicalCandidates.first?.candidate.subject == "Jack")
                    #expect(result.canonicalCandidates.first?.candidate.object == "June 20")
                    let evidence = try #require(result.canonicalCandidates.first?.candidate.evidenceQuote)
                    #expect(r.request.sourceText.contains(evidence))
                    #expect(evidence.contains("Jack's birthday is June 20."))
                }
            }
        }
    }

    @Test func invalidResponseEnvelopesStillFail() async throws {
        let original = groupedRequest()
        let r = ShapedFactRequest(request: original.request, sourceRevision: original.sourceRevision,
            shapeIDs: ["birthday"], workBudget: original.workBudget)
        let modelSpec = groupingSpec
        for raw in [#"{"birthdays":null}"#, #"{"birthdays":{}}"#, #"{"unknown":[]}"#] {
            let provider = TinyFactTemplateAdapter(spec: modelSpec) { _, _ in raw }
            await #expect(throws: FactExtractionError.self) { try await provider.extractShaped(r) }
        }
    }
}


extension P09FactQualificationTests {
    @Test func malformedSiblingRowsAndDuplicatesDoNotDiscardValidFactsAtBudget() async throws {
        let original = groupedRequest(maximumFacts: 1)
        let r = ShapedFactRequest(request: original.request, sourceRevision: original.sourceRevision,
            shapeIDs: ["birthday"], workBudget: original.workBudget)
        let modelSpec = groupingSpec
        let valid = #"{"person":"Jack","date":"June 20"}"#
        for invalid in ["null", "false", "0", #""unexpected""#, "[]",
                        #"{"person":"Jack"}"#,
                        #"{"person":"Jack","date":"June 20","unknown":""}"#] {
            let raw = "{\"birthdays\":[" + invalid + "," + valid + "," + invalid + "," + valid + "]}"
            let provider = TinyFactTemplateAdapter(spec: modelSpec) { _, _ in raw }
            let result = try await provider.extractShaped(r)
            #expect(result.coverage.complete)
            #expect(result.outcome == .completeWithResults)
            #expect(result.canonicalCandidates.count == 1)
            #expect(result.canonicalCandidates.first?.candidate.subject == "Jack")
            #expect(result.canonicalCandidates.first?.candidate.object == "June 20")
            #expect(result.rejectedReasons.filter { $0 == "malformed_candidate_fields" }.count == 2)
            #expect(result.rejectedReasons.contains("duplicate_model_candidate"))
        }
    }
}
