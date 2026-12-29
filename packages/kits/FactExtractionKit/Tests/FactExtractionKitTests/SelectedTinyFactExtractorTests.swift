import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders

@Suite struct SelectedTinyFactExtractorTests {
    private func library() throws -> FactTemplateLibrary {
        let objects = [
            #"{"schema_version":2,"template":"birthday","parent":"Demographics","shape":"factoid","bit":2,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{"relative":{"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"]}},"slot_map":{"subject":["subject"],"value":["date_as_written"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"birthday_on","object":"value"}]}}"#,
            #"{"schema_version":2,"template":"occupation","parent":"Routine Activities","shape":"factoid","bit":9,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{},"slot_map":{"subject":["subject"],"value":["role","employer"],"qualifier":["employer"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"works_at","object":"qualifier"},{"predicate":"has_role","object":"value"}]}}"#
        ]
        return try FactTemplateLibrary(definitions:objects.map {try JSONDecoder().decode(FactTemplateDefinition.self,from:Data($0.utf8))},digest:"test-library")
    }
    private struct Selector: FactSpanListSelector {
        let enabled:Bool
        func split(text:String,maximumContentTokens:Int) async throws -> [FactTemplateSourceSpan] { [.init(text:text,startScalar:0,endScalar:text.unicodeScalars.count)] }
        func find(text:String) async throws -> [FactTemplateFinding] { enabled ? [.init(template:"birthday",variant:"relative",confidence:1),.init(template:"occupation",confidence:0.75)] : [] }
    }
    private actor BudgetRecorder {
        var values: [Int] = []
        func record(_ value: Int) { values.append(value) }
    }
    private struct BudgetSelector: FactSpanListSelector {
        let recorder: BudgetRecorder
        var spanBudget: Int { 300 }
        func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
            await recorder.record(maximumContentTokens)
            return [.init(text: text, startScalar: 0, endScalar: text.unicodeScalars.count)]
        }
        func find(text: String) async throws -> [FactTemplateFinding] { [] }
    }
    @Test func testExtractorPassesSelectorSpanBudgetToSplit() async throws {
        let recorder = BudgetRecorder()
        let selector: any FactTemplateSelector = BudgetSelector(recorder: recorder)
        let extractor = try SelectedTinyFactExtractor(spec: spec, library: library(), selector: selector) { _, _ in
            Issue.record("empty selection must not generate")
            return "{}"
        }
        _ = try await extractor.extractShaped(request())
        #expect(await recorder.values == [300])
    }
    @Test func testDefaultSelectorSpanBudgetIs510() {
        let selector: any FactTemplateSelector = Selector(enabled: false)
        #expect(selector.spanBudget == 510)
    }
    private func request() -> ShapedFactRequest {
        let text="Jane's birthday is next week. Jane is an engineer at Acme."
        return .init(request:.init(sourceID:"source",sourceDigest:"digest",sourceText:text,eligibleSourceSpans:[.init(start:0,end:text.unicodeScalars.count,startUTF8Byte:0,endUTF8Byte:text.utf8.count)],maximumFacts:8),sourceRevision:.init(estateID:"estate",sourceID:"source",contentDigest:"digest",contextRevision:""),shapeIDs:[],sourceContext:#"{"conversation_date":"2026-09-26","speaker":"user"}"#,workBudget:.init(maximumInputTokens:6144,maximumChunks:8,maximumFacts:8))
    }
    private var spec:FactExtractorModelSpec { .init(providerID:"test",modelID:"tiny",modelVersion:"1",schemaVersion:"1",extractorKind:.specializedModel,maximumInputCharacters:10000,maximumFactsPerSource:8) }
    /// One generation per list entry, in list order. An entry whose output is not complete JSON is refused by
    /// name and the next entry still runs. The Rust twin is
    /// `each_list_entry_is_one_call_and_incomplete_output_refuses_only_that_entry`.
    @Test func testEachListEntryIsOneCallAndIncompleteOutputRefusesOnlyThatEntry() async throws {
        actor Prompts { var all:[String]=[]; func add(_ prompt:String) { all.append(prompt) } }
        let prompts=Prompts()
        let extractor=try SelectedTinyFactExtractor(spec:spec,library:library(),selector:Selector(enabled:true)) { prompt,_ in
            await prompts.add(prompt)
            if prompt.contains(#""birthday.relative""#) { return #"{"birthday.relative": ["# }
            return #"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"},{"subject":"Jane","value":"invented","qualifier":"Acme"}]}"#
        }
        let result=try await extractor.extractShaped(request())
        let text=request().request.sourceText
        let sent=await prompts.all
        #expect(sent == [try SelectedTinyFactExtractor.render(library:library(),selection:.init(template:"birthday",variant:"relative"),text:text),
                        try SelectedTinyFactExtractor.render(library:library(),selection:.init(template:"occupation"),text:text)])
        #expect(result.rejectedReasons == ["birthday.relative:incomplete_output","occupation:ungrounded"])
        #expect(result.stopReason == nil)
        #expect(result.canonicalCandidates.count == 1)
        let occupation=try #require(result.canonicalCandidates.first)
        #expect(occupation.candidate.object == "Acme")
        #expect(occupation.canonicalValue.templatePayload?.fields["value"] == "engineer")
        #expect(occupation.canonicalValue.templatePayload?.conversationDate == "2026-09-26")
        #expect(FactTemplateProjection.validate(candidate:occupation.candidate,value:occupation.canonicalValue,source:text,library:try library()))
        // Each payload carries its template's library bit; the extractor exposes the table.
        #expect(occupation.canonicalValue.templatePayload?.bit == 9)
        #expect(extractor.templateLibrary?.templateBits == ["birthday":2,"occupation":9])
    }
    /// A generation that fails as a subdivision request is that entry's incomplete output; any other error, a malformed
    /// worker response included, fails the source. The Rust twin is `generation_errors_refuse_the_entry_or_fail_the_source`.
    @Test func testGenerationErrorsRefuseTheEntryOrFailTheSource() async throws {
        func run(_ error:FactExtractionError) async throws -> ShapedFactResult {
            try await SelectedTinyFactExtractor(spec:spec,library:library(),selector:Selector(enabled:true)) { prompt,_ in
                if prompt.contains(#""birthday.relative""#) { throw error }
                return #"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#
            }.extractShaped(request())
        }
        let result=try await run(.needsSubdivision("native request exceeded the model context or output budget"))
        #expect(result.rejectedReasons == ["birthday.relative:incomplete_output"])
        #expect(result.canonicalCandidates.count == 1)
        do { _=try await run(.malformedResponse("NuExtract worker response protocol or request identity mismatch")); Issue.record("a worker fault must fail the source") }
        catch FactExtractionError.malformedResponse(let reason) { #expect(reason == "NuExtract worker response protocol or request identity mismatch") }
        do { _=try await run(.inferenceFailed("engine")); Issue.record("an engine failure must fail the source") }
        catch FactExtractionError.inferenceFailed(let reason) { #expect(reason == "engine") }
    }
    /// An output whose root is not the template's single key, or whose value is not a list, is a wrong key for that
    /// entry; `[]` holds nothing. The Rust twin is `a_wrong_key_refuses_the_entry_and_an_empty_list_holds_nothing`.
    @Test func testAWrongKeyRefusesTheEntryAndAnEmptyListHoldsNothing() async throws {
        struct Occupation: FactSpanListSelector {
            func split(text:String,maximumContentTokens:Int) async throws -> [FactTemplateSourceSpan] { [.init(text:text,startScalar:0,endScalar:text.unicodeScalars.count)] }
            func find(text:String) async throws -> [FactTemplateFinding] { [.init(template:"occupation",confidence:0.5)] }
        }
        for (raw,reasons) in [(#"{"occupations":[]}"#,["occupation:wrong_key"]),(#"{"occupation":[],"birthday":[]}"#,["occupation:wrong_key"]),
                              (#"{"occupation":{"subject":"Jane"}}"#,["occupation:wrong_key"]),(#""occupation""#,["occupation:wrong_key"]),
                              (#"{"occupation":[]}"#,[])] {
            let result=try await SelectedTinyFactExtractor(spec:spec,library:library(),selector:Occupation()) { _,_ in raw }.extractShaped(request())
            #expect(result.rejectedReasons == reasons, Comment(rawValue: raw))
            #expect(result.canonicalCandidates.isEmpty)
        }
    }
    /// Grounding and evidence use the same whole-word occurrence: "Russia" grounds only at the later whole word, and
    /// the evidence quotes it, not the earlier "Russian". The Rust twin is `evidence_quotes_the_whole_word_occurrence`.
    @Test func testEvidenceQuotesTheWholeWordOccurrence() async throws {
        struct Occupation: FactSpanListSelector {
            func split(text:String,maximumContentTokens:Int) async throws -> [FactTemplateSourceSpan] { [.init(text:text,startScalar:0,endScalar:text.unicodeScalars.count)] }
            func find(text:String) async throws -> [FactTemplateFinding] { [.init(template:"occupation",confidence:0.5)] }
        }
        let text="Russian tea first. Then Jane, an engineer, moved to Russia."
        let request=ShapedFactRequest(request:.init(sourceID:"source",sourceDigest:"digest",sourceText:text,eligibleSourceSpans:[.init(start:0,end:text.unicodeScalars.count,startUTF8Byte:0,endUTF8Byte:text.utf8.count)],maximumFacts:8),sourceRevision:.init(estateID:"estate",sourceID:"source",contentDigest:"digest",contextRevision:""),shapeIDs:[],workBudget:.init(maximumInputTokens:6144,maximumChunks:8,maximumFacts:8))
        let result=try await SelectedTinyFactExtractor(spec:spec,library:library(),selector:Occupation()) { _,_ in
            #"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Russia"}]}"#
        }.extractShaped(request)
        #expect(result.rejectedReasons == [])
        #expect(result.canonicalCandidates.first?.candidate.evidenceQuote == "Jane, an engineer, moved to Russia")
    }
    /// The text-first prompt (contract 2.0.0 C5 v2): the span, then the one template's schema. Source metadata stays
    /// out of the model input and in the saved provenance.
    @Test func testTextFirstPromptOmitsMetadataButPreservesSourceAndSavedProvenance() async throws {
        let source = "  Jane's birthday is next week.\nJane is an engineer at Acme.  "
        let prompt = try SelectedTinyFactExtractor.render(library:library(),selection:.init(template:"birthday",variant:"relative"),text:source)
        #expect(prompt == "<|input|>\n### Text:\n" + source + "\n\n### Template:\n{\n    \"birthday.relative\": [\n        {\n            \"qualifier\": \"\",\n            \"subject\": \"\",\n            \"value\": \"\"\n        }\n    ]\n}\n<|output|>")
        let extractor=try SelectedTinyFactExtractor(spec:spec,library:library(),selector:Selector(enabled:true)) { sent,_ in
            #expect(!sent.contains("2026-09-26"))
            #expect(!sent.contains("speaker"))
            return sent.contains(#""birthday.relative""#) ? #"{"birthday.relative":[{"subject":"Jane","value":"next week","qualifier":""}]}"# : #"{"occupation":[]}"#
        }
        let result=try await extractor.extractShaped(request())
        let payload=try #require(result.canonicalCandidates.first?.canonicalValue.templatePayload)
        #expect(payload.conversationDate == "2026-09-26")
        #expect(payload.speaker == "user")
        #expect(payload.fields["value"] == "next week")
        #expect(payload.sourceRowID == "source#0")
    }
    @Test func testEmptySelectionDoesNotGenerate() async throws {
        let extractor=try SelectedTinyFactExtractor(spec:spec,library:library(),selector:Selector(enabled:false)) { _,_ in Issue.record("must not generate for empty selection");return "{}" }
        let result=try await extractor.extractShaped(request())
        #expect(result.outcome == .completeEmpty)
    }
    /// A list that repeats an entry, or carries a confidence outside 0...1, is the selector breaking its
    /// contract: it is refused before anything is generated.
    @Test func testAListThatBreaksItsContractIsRefused() async throws {
        struct Listed: FactSpanListSelector {
            let findings:[FactTemplateFinding]
            func split(text:String,maximumContentTokens:Int) async throws -> [FactTemplateSourceSpan] { [.init(text:text,startScalar:0,endScalar:text.unicodeScalars.count)] }
            func find(text:String) async throws -> [FactTemplateFinding] { findings }
        }
        for findings in [[FactTemplateFinding(template:"occupation",confidence:0.5),.init(template:"occupation",confidence:0.75)],
                         [FactTemplateFinding(template:"occupation",confidence:1.5)]] {
            let extractor=try SelectedTinyFactExtractor(spec:spec,library:library(),selector:Listed(findings:findings)) { _,_ in Issue.record("must not generate");return "{}" }
            do { _=try await extractor.extractShaped(request()); Issue.record("accepted \(findings)") }
            catch FactExtractionError.invalidRequest(let reason) { #expect(reason == "selector list contract mismatch") }
        }
    }
    /// Each canonical candidate's payload carries the confidence of the list entry that routed its span to
    /// its template, beside the fact confidence, which is the parser's 0.5 when no judge is configured.
    @Test func testEachCandidateCarriesItsEntrysFinderConfidence() async throws {
        let extractor=try SelectedTinyFactExtractor(spec:spec,library:library(),selector:Selector(enabled:true)) { prompt,_ in
            prompt.contains(#""birthday.relative""#)
                ? #"{"birthday.relative":[{"subject":"Jane","value":"next week","qualifier":""}]}"#
                : #"{"occupation":[{"subject":"Jane","value":"engineer","qualifier":"Acme"}]}"#
        }
        let result=try await extractor.extractShaped(request())
        let payloads=result.canonicalCandidates.map { $0.canonicalValue.templatePayload! }
        #expect(payloads.map(\.template) == ["birthday","occupation"])
        #expect(payloads.map(\.finderConfidence) == [1,0.75])
        #expect(payloads.map(\.confidence) == [0.5,0.5])
        #expect(result.canonicalCandidates.map(\.candidate.confidence) == [0.5,0.5])
        // The wire key is `finder_confidence`, beside `confidence`.
        let json=try JSONSerialization.jsonObject(with:JSONEncoder().encode(payloads[1])) as! [String:Any]
        #expect(json["finder_confidence"] as? Double == 0.75)
        #expect(json["confidence"] as? Double == 0.5)
        #expect(json["finderConfidence"] == nil)
    }
    @Test func testBirthdayPrecisionRejectsAgeAndNeverAddsMissingCalendarParts() throws {
        let library=try library()
        let cases:[(String,String,Bool)] = [
            ("relative","30th",false),("relative","next week",true),
            ("month_only","June",true),("month_only","June 2000",false),
            ("month_day","June 14",true),("full_date","June 14",false),
            ("full_date","June 14 2000",true),("full_date","February 30 2000",false)
        ]
        for (variant,date,expected) in cases {
            let source="Laura's birthday is " + date + "."
            let payload=FactTemplatePayload(template:"birthday",variant:variant,parent:"Demographics",
                fields:["subject":"Laura","value":date,"qualifier":""],conversationDate:nil,speaker:nil,sourceRowID:"source",libraryDigest:library.digest)
            let triple=FactTemplateProjection.project(payload,library:library)
            let candidate=FactCandidate(subject:triple.subject,predicate:triple.predicate,object:triple.object,
                evidenceQuote:source,confidence:0.5,assertionKind:.asserted)
            #expect(FactTemplateProjection.validVariant(payload) == expected, Comment(rawValue: date))
            let value=try #require(FactTemplateProjection.canonical(payload:payload,library:library))
            #expect(FactTemplateProjection.validate(candidate:candidate,value:value,source:source,library:library) == expected, Comment(rawValue: date))
            #expect(value.templatePayload?.fields["value"] == date)
        }
    }
    @Test func testModelAliasesRoundTripAndRejectWrongFieldKeys() async throws {
        let base=try library()
        var objects=try base.templates.values.map { try JSONSerialization.jsonObject(with:JSONEncoder().encode($0)) as! [String:Any] }
        for index in objects.indices where objects[index]["template"] as? String == "birthday" {
            var variants=objects[index]["variants"] as! [String:[String:Any]]
            variants["relative"]!["model_list_alias"]="Birthdays"
            variants["relative"]!["model_field_aliases"]=["subject":"Whose birthday","value":"When is the birthday relative to now","qualifier":"Birthday note"]
            objects[index]["variants"]=variants
        }
        let aliases=try FactTemplateLibrary(definitions:objects.map { try JSONDecoder().decode(FactTemplateDefinition.self,from:JSONSerialization.data(withJSONObject:$0)) },digest:"aliases")
        let prompt=try SelectedTinyFactExtractor.render(library:aliases,selection:.init(template:"birthday",variant:"relative"),text:"Jane's birthday is next week.")
        #expect(prompt.contains("Whose birthday"))
        #expect(!prompt.contains("\"value\""))
        for wrongKeys in [false,true] {
            let raw = wrongKeys
                ? #"{"Birthdays":[{"subject":"Jane","value":"next week","qualifier":""}]}"#
                : #"{"Birthdays":[{"Whose birthday":"Jane","When is the birthday relative to now":"next week","Birthday note":""}]}"#
            let extractor=SelectedTinyFactExtractor(spec:spec,library:aliases,selector:Selector(enabled:true)) { prompt,_ in
                prompt.contains("Whose birthday") ? raw : #"{"occupation":[]}"#
            }
            let result=try await extractor.extractShaped(request())
            #expect(result.canonicalCandidates.count == (wrongKeys ? 0 : 1))
            if !wrongKeys {
                #expect(result.canonicalCandidates[0].canonicalValue.templatePayload?.fields == ["subject":"Jane","value":"next week","qualifier":""])
            }
        }
        // Aliases are validated against all fields, including unchanged canonical names.
        var invalid=objects.first { $0["template"] as? String == "occupation" }!
        invalid["model_field_aliases"]=["subject":"value"]
        #expect(throws: (any Error).self) {
            try FactTemplateLibrary(definitions:[JSONDecoder().decode(FactTemplateDefinition.self,from:JSONSerialization.data(withJSONObject:invalid))],digest:"bad")
        }
    }

    /// purchase: a fact whose `action` is fixed to "bought" (contract 2.0.0 C1).
    private func purchaseLibrary() throws -> FactTemplateLibrary {
        let object = #"{"schema_version":2,"template":"purchase","parent":"Transactions","shape":"fact","bit":28,"fields":["actor","action","object","when","where","outcome","price"],"field_types":{"actor":"string","action":"string","object":"string","when":"string","where":"string","outcome":"string","price":"string"},"required_fields":["action"],"variants":{},"slot_map":{"actor":["buyer"],"object":["item"]},"fixed":{"action":"bought"},"extras":["price"],"projection":{"subject":["actor","object","action"],"predicates":[{"predicate":"purchased","object":"object"},{"predicate":"purchased","object":"action"}]}}"#
        return try FactTemplateLibrary(definitions:[JSONDecoder().decode(FactTemplateDefinition.self,from:Data(object.utf8))],digest:"purchase-library")
    }
    private struct PurchaseSelector: FactSpanListSelector {
        func split(text:String,maximumContentTokens:Int) async throws -> [FactTemplateSourceSpan] { [.init(text:text,startScalar:0,endScalar:text.unicodeScalars.count)] }
        func find(text:String) async throws -> [FactTemplateFinding] { [.init(template:"purchase",confidence:1)] }
    }
    private func purchaseRequest(_ text:String) -> ShapedFactRequest {
        .init(request:.init(sourceID:"source",sourceDigest:"digest",sourceText:text,eligibleSourceSpans:[.init(start:0,end:text.unicodeScalars.count,startUTF8Byte:0,endUTF8Byte:text.utf8.count)],maximumFacts:8),sourceRevision:.init(estateID:"estate",sourceID:"source",contentDigest:"digest",contextRevision:""),shapeIDs:[],workBudget:.init(maximumInputTokens:6144,maximumChunks:8,maximumFacts:8))
    }
    /// A fixed field is not in the prompt; the parser sets it after a row decodes, the required-field and
    /// projection checks see it, grounding and evidence skip it, and an empty row stays empty.
    @Test func testFixedFieldIsSetByTheParserAndExemptFromGrounding() async throws {
        let library=try purchaseLibrary(), text="I got a bike for $300."
        let prompt=try SelectedTinyFactExtractor.render(library:library,selection:.init(template:"purchase"),text:text)
        #expect(prompt.contains(#""actor": """#))
        #expect(!prompt.contains(#""action""#))
        let rows=#"{"purchase":[{"actor":"I","object":"a bike","when":"","where":"","outcome":"","price":"$300"},{"actor":"","object":"","when":"","where":"","outcome":"","price":""},{"actor":"I","action":"bought","object":"a bike","when":"","where":"","outcome":"","price":""}]}"#
        let extractor=SelectedTinyFactExtractor(spec:spec,library:library,selector:PurchaseSelector()) { sent,_ in
            #expect(!sent.contains(#""action""#)); return rows
        }
        let result=try await extractor.extractShaped(purchaseRequest(text))
        #expect(result.canonicalCandidates.count == 1)
        #expect(result.rejectedReasons == ["purchase:wrong_fields"])
        let fact=try #require(result.canonicalCandidates.first)
        #expect(fact.canonicalValue.templatePayload?.fields == ["actor":"I","action":"bought","object":"a bike","when":"","where":"","outcome":"","price":"$300"])
        #expect(fact.candidate.subject == "I")
        #expect(fact.candidate.predicate == "purchased")
        #expect(fact.candidate.object == "a bike")
        #expect(fact.candidate.evidenceQuote == "I got a bike for $300")
        #expect(FactTemplateProjection.validate(candidate:fact.candidate,value:fact.canonicalValue,source:text,library:library))
        // The storage guard requires the fixed word exactly: a payload carrying another action is refused.
        let payload=try #require(fact.canonicalValue.templatePayload)
        var fields=payload.fields; fields["action"]="got"
        let other=FactTemplatePayload(template:payload.template,variant:nil,parent:payload.parent,fields:fields,conversationDate:nil,speaker:nil,sourceRowID:payload.sourceRowID,libraryDigest:payload.libraryDigest,bit:payload.bit)
        let otherValue=try #require(FactTemplateProjection.canonical(payload:other,library:library))
        #expect(!FactTemplateProjection.validate(candidate:fact.candidate,value:otherValue,source:text,library:library))
    }
    /// A purchase row with only the fixed action still satisfies the required field and projects to it.
    @Test func testFixedFieldSatisfiesTheRequiredFieldAndTheProjection() async throws {
        let text="Ann paid $300."
        let extractor=SelectedTinyFactExtractor(spec:spec,library:try purchaseLibrary(),selector:PurchaseSelector()) { _,_ in
            #"{"purchase":[{"actor":"Ann","object":"","when":"","where":"","outcome":"","price":"$300"}]}"#
        }
        let result=try await extractor.extractShaped(purchaseRequest(text))
        let fact=try #require(result.canonicalCandidates.first)
        #expect([fact.candidate.subject,fact.candidate.predicate,fact.candidate.object] == ["Ann","purchased","bought"])
    }

}
