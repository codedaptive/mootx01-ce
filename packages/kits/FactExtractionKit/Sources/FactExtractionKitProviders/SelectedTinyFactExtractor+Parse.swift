import Foundation
import FactExtractionKit

extension SelectedTinyFactExtractor {
    /// The fixed no-model check on one entry's output (contract 2.0.0 C5 v2).
    /// The output must be JSON (`incomplete_output`) holding exactly the
    /// template's key with a list value (`wrong_key`); `[]` holds nothing.
    /// Each row is refused with one named reason, checked in this order:
    /// - `wrong_fields`: not an object of exactly the prompt's aliases with string values;
    /// - a row whose every asked value is empty or only Unicode White_Space is "nothing here": no fact and no refusal;
    /// - the template's fixed fields are then set;
    /// - `ungrounded`: a non-empty, non-fixed value that is not in the span as whole words (`wholeWordRange`),
    ///   a glue scalar beside the match, or at the value's own first or last scalar, counting as no boundary
    ///   (so a control at a value's edge is `ungrounded`, not `control_in_evidence`);
    /// - `missing_required`: a required field, or every field of a required-any-of group, is blank;
    /// - `invalid_birthday_precision`, `field_too_long`, `evidence_too_wide`;
    /// - `control_in_evidence`: the evidence interval holds a control or bidi control (`GroundingText.isControl`);
    /// - `invalid_projection`.
    /// Reasons are prefixed with the selection key. The Rust twin is `parse`.
    func parse(_ raw:String,selection:FactTemplateSelection,text:String,date:String?,speaker:String?,rowID:String) throws -> (accepted:[ShapedFactCandidate],rejected:[String]) {
        let key=selection.key
        // Fragments are allowed so a bare JSON string or number is a wrong key, as serde_json reads it.
        guard let data=raw.data(using:.utf8), let json=try? JSONSerialization.jsonObject(with:data,options:.fragmentsAllowed) else { return ([],["\(key):incomplete_output"]) }
        let layout=try library.layout(selection)
        guard let root=json as? [String:Any],root.count==1,let rows=root[layout.modelList(selection)] as? [Any] else { return ([],["\(key):wrong_key"]) }
        // The model is asked for every field except the template's fixed ones.
        let fixed=library.templates[selection.template]!.fixed, asked=layout.fields.filter { fixed[$0] == nil }
        let normalizedText=GroundingText(text)
        var result:[ShapedFactCandidate]=[],rejected:[String]=[]
        func blank(_ field:String,_ fields:[String:String]) -> Bool { fields[field]?.trimmingCharacters(in:.whitespacesAndNewlines).isEmpty != false }
        for row in rows {
            guard let modelFields=row as? [String:String],Set(modelFields.keys)==Set(asked.map(layout.modelField)) else { rejected.append("\(key):wrong_fields"); continue }
            var fields=Dictionary(uniqueKeysWithValues:asked.map { ($0,modelFields[layout.modelField($0)]!) })
            // A row whose every asked value is blank (empty, or only Unicode White_Space, the set
            // `GroundingText` collapses) is "nothing here". A row with any non-blank value is grounded as is.
            if fields.values.allSatisfy({ $0.unicodeScalars.allSatisfy(\.properties.isWhitespace) }) { continue }
            // Fixed words are set once a row has content, so the required-field and projection checks see
            // them; grounding and evidence skip them, as the word need not appear in the text.
            fields.merge(fixed) { _, word in word }
            let extracted=fields.filter { fixed[$0.key] == nil && !$0.value.isEmpty }
            guard extracted.values.allSatisfy({ normalizedText.wholeWordRange(of:$0) != nil }) else { rejected.append("\(key):ungrounded");continue }
            guard !layout.requiredFields.contains(where:{ blank($0,fields) }),
                  (layout.requiredAnyOf ?? []).allSatisfy({ $0.contains { !blank($0,fields) } }) else { rejected.append("\(key):missing_required");continue }
            let payload=FactTemplatePayload(template:selection.template,variant:selection.variant,parent:library.templates[selection.template]!.parent,fields:fields,conversationDate:date,speaker:speaker,sourceRowID:rowID,libraryDigest:library.digest,bit:library.templates[selection.template]!.bit)
            guard FactTemplateProjection.validVariant(payload) else { rejected.append("\(key):invalid_birthday_precision");continue }
            let p=FactTemplateProjection.project(payload, library: library)
            guard p.subject.unicodeScalars.count<=FactGroundingValidator.maximumFieldCharacters,p.object.unicodeScalars.count<=FactGroundingValidator.maximumFieldCharacters else { rejected.append("\(key):field_too_long");continue }
            guard let evidence=normalizedText.evidence(values:Array(extracted.values)) else { rejected.append("\(key):evidence_too_wide");continue }
            guard !evidence.unicodeScalars.contains(where:GroundingText.isControl) else { rejected.append("\(key):control_in_evidence");continue }
            // 0.5 is the parser's fixed confidence; the judge, when configured, replaces it (`scored`).
            let candidate=FactCandidate(subject:p.subject,predicate:p.predicate,object:p.object,evidenceQuote:evidence,confidence:0.5,assertionKind:.asserted)
            guard let value=FactTemplateProjection.canonical(payload:payload, library: library),
                  FactTemplateProjection.validate(candidate:candidate,value:value,source:text,library:library) else {rejected.append("\(key):invalid_projection");continue}
            result.append(.init(candidate:candidate,canonicalValue:value))
        }
        return (result,rejected)
    }
}
