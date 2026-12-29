import Foundation
import FactExtractionKit
import LocusKit
import Testing
@testable import GeniusLocusKit

@Suite("Selected template fact persistence boundary")
struct SelectedTemplateFactProgressTests {
    /// The occupation factoid (schema_version 2) with its projection block, digest "test".
    static func library() throws -> FactTemplateLibrary {
        let definition=#"{"schema_version":2,"template":"occupation","parent":"Routine Activities","shape":"factoid","bit":9,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{},"slot_map":{"subject":["subject"],"value":["role","employer"],"qualifier":["employer"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"works_at","object":"qualifier"},{"predicate":"has_role","object":"value"}]}}"#
        return try FactTemplateLibrary(definitions:[JSONDecoder().decode(FactTemplateDefinition.self,from:Data(definition.utf8))],digest:"test")
    }
    @Test func secondaryFieldsDoNotCollapseAtGroundingOrIdentity() throws {
        let library=try Self.library()
        let text="Jane is an engineer and manager at Acme."
        let span=FactSourceSpan(start:0,end:text.unicodeScalars.count,startUTF8Byte:0,endUTF8Byte:text.utf8.count)
        let request=FactExtractionRequest(sourceID:"source",sourceDigest:"digest",sourceText:text,eligibleSourceSpans:[span],maximumFacts:8)
        let spec=FactExtractorModelSpec(providerID:"test",modelID:"tiny",modelVersion:"1",schemaVersion:"selector",extractorKind:.specializedModel,maximumInputCharacters:1000,maximumFactsPerSource:8)
        let pairs=["engineer","manager"].map { role -> ShapedFactCandidate in
            let payload=FactTemplatePayload(template:"occupation",variant:nil,parent:"Routine Activities",fields:["subject":"Jane","qualifier":"Acme","value":role],conversationDate:"2026-09-26",speaker:nil,sourceRowID:"source#0",libraryDigest:"test",bit:9)
            let raw=FactCandidate(subject:"Jane",predicate:"works_at",object:"Acme",evidenceQuote:text,confidence:0.5,assertionKind:.asserted)
            return .init(candidate:raw,canonicalValue:FactTemplateProjection.canonical(payload:payload,library:library)!)
        }
        let response=FactExtractionResponse(sourceDigest:"digest",providerID:"test",modelID:"tiny",modelVersion:"1",schemaVersion:"selector",candidates:pairs.map(\.candidate))
        let result=ShapedFactResult(response:response,canonicalCandidates:pairs,coverage:.init(requestedShapeIDs:["work"],coveredSpansByShape:["work":[span]],complete:true),rejectedReasons:[],outcome:.completeWithResults)
        var progress=TypedFactProgress()
        try progress.append(result:result,excludedShapeIDs:[],qualificationWorkKey:nil,request:request,chunk:.init(text:text,span:span),spec:spec,library:library,expectedShapeIDs:["work"])
        #expect(progress.candidates.count==2)
        // A template value is checked against the extractor's library; without one it is refused.
        var unguarded=TypedFactProgress()
        #expect(throws: FactExtractionError.self) {
            try unguarded.append(result:result,excludedShapeIDs:[],qualificationWorkKey:nil,request:request,chunk:.init(text:text,span:span),spec:spec,library:nil,expectedShapeIDs:["work"])
        }
        #expect(try FactDerivationAdapter.canonicalIdentity(pairs[0].canonicalValue) != FactDerivationAdapter.canonicalIdentity(pairs[1].canonicalValue))
        let stored=try JSONDecoder().decode(KGFactTemplatePayload.self,from:JSONEncoder().encode(pairs[1].canonicalValue.templatePayload!))
        #expect(stored.fields["value"]=="manager")
        #expect(stored.conversationDate=="2026-09-26")
        // ADR-037: the stored fact's mask is the payload's library bit; a
        // payload written before template bits existed records none.
        #expect(FactDerivationAdapter.templateBitmap(pairs[0].canonicalValue) == 1 << 9)
        let legacy=FactTemplatePayload(template:"occupation",variant:nil,parent:"Routine Activities",fields:["subject":"Jane","qualifier":"Acme","value":"engineer"],conversationDate:nil,speaker:nil,sourceRowID:"source#0",libraryDigest:"test")
        #expect(FactDerivationAdapter.templateBitmap(FactTemplateProjection.canonical(payload:legacy,library:library)!) == 0)
        var tampered=pairs[0].canonicalValue.templatePayload!.fields
        tampered["value"]="invented"
        let bad=FactTemplatePayload(template:"occupation",variant:nil,parent:"Routine Activities",fields:tampered,conversationDate:nil,speaker:nil,sourceRowID:"source#0",libraryDigest:"test")
        #expect(!FactDerivationAdapter.validatesCanonical(candidate:pairs[0].candidate,value:FactTemplateProjection.canonical(payload:bad,library:library)!,source:text,library:library))
    }
}
