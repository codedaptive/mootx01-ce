import Foundation
import FactExtractionKit

extension SelectedTinyFactExtractor {
    /// `extractShaped` with every stage live (`stage` nil), or one prefetch
    /// stage: that stage's model runs and keeps its answers, the stages
    /// before it come only from what was kept (a record or entry without them
    /// is skipped), the stages after it do not run, and the result is nil.
    func walk(_ request:ShapedFactRequest, stage:SelectedStage?) async throws -> ShapedFactResult? {
        guard request.request.maximumFacts>0, request.request.maximumFacts<=spec.maximumFactsPerSource,
              request.workBudget.maximumFacts>0,request.workBudget.maximumChunks>0,request.workBudget.maximumInputTokens>0 else { throw FactExtractionError.invalidRequest("invalid selected Tiny budget") }
        let spans=try await selector.split(text:request.request.sourceText,maximumContentTokens:selector.spanBudget)
        guard spans.count<=request.workBudget.maximumChunks else { throw FactExtractionError.needsSubdivision("selector span budget exceeded") }
        let context=request.sourceContext.flatMap { $0.data(using:.utf8) }.flatMap { try? JSONSerialization.jsonObject(with:$0) as? [String:String] }
        let date=context?["conversation_date"], speaker=context?["speaker"] ?? request.attribution
        var accepted:[ShapedFactCandidate]=[], rejected:[String]=[], seen=Set<String>()
        var next=0
        let scalars=Array(request.request.sourceText.unicodeScalars)
        for span in spans {
            guard span.startScalar==next,span.endScalar>span.startScalar,span.endScalar<=scalars.count,
                  String(String.UnicodeScalarView(scalars[span.startScalar..<span.endScalar]))==span.text else { throw FactExtractionError.invalidRequest("selector spans are not exact source partitions") }
            next=span.endScalar
        }
        guard next==scalars.count else { throw FactExtractionError.invalidRequest("selector omitted source text") }
        // Each span length-prefixed, so no two span lists share a key (span text may hold any character).
        let texts=spans.map(\.text), record=texts.map { String($0.utf8.count)+":"+$0 }.joined()
        var passes:[FactSelectorPass]=[], finderSeconds=0.0
        for pass in 0..<selector.findPasses {
            if case .find(let current)=stage, pass>current { break }
            if let kept=stages.pass(pass, record:record) { passes.append(kept.value); finderSeconds+=kept.seconds }
            else if stage == nil || stage == .find(pass) {
                let started=ContinuousClock.now
                let value=try await selector.findPass(pass, spans:texts)
                let seconds=Self.seconds(since:started)
                observer?.observe(.modelCall(stage:.find, seconds:seconds))
                stages.keep(value, seconds:seconds, pass:pass, record:record); passes.append(value); finderSeconds+=seconds
            } else { return nil }
        }
        if case .find=stage { return nil }
        let explained=try selector.routeExplained(spans:texts, passes:passes)
        let routed=explained.entries
        // The route is the selector's contract; one that repeats an entry on a span, names no
        // span of the record or carries a non-probability is refused rather than generated twice or trusted.
        guard Set(routed.map { "\($0.span)\u{0}"+$0.finding.selection.key }).count==routed.count,
              routed.allSatisfy({ spans.indices.contains($0.span) && $0.finding.confidence.isFinite && (0...1).contains($0.finding.confidence) })
        else { throw FactExtractionError.invalidRequest("selector list contract mismatch") }
        if stage == nil {
            observer?.observe(.record(sourceID:request.request.sourceID, spans:spans, route:explained, finderSeconds:finderSeconds))
        }
        for entry in routed {
            let index=entry.span, span=spans[index], finding=entry.finding
            try Task.checkCancellation()
            if let end=request.workBudget.deadlineUnixMilliseconds, UnixMilliseconds.from(Date())>=end { throw FactExtractionError.timedOut("selected Tiny deadline") }
            let selection=finding.selection
            let prompt=try Self.render(library:library,selection:selection,text:span.text)
            // Both engines report an output that ended (or stopped) before its JSON closed,
            // and a prompt with no room left for one, as a subdivision request; through the
            // runtime manager it arrives as `needsSubdivision` from `requestLimitExceeded`.
            // That is this entry's incomplete output. Every other error, including a
            // malformed worker response (a protocol or transport fault), fails the source.
            let raw:String?, generationSeconds:Double
            let generationKey=prompt+"\u{0}"+String(request.workBudget.maximumInputTokens)
            if let kept=stages.generation(generationKey) { raw=kept.raw; generationSeconds=kept.seconds }
            else if stage == nil || stage == .generate {
                let started=ContinuousClock.now
                do { raw=try await generate(prompt,request.workBudget) }
                catch FactExtractionError.needsSubdivision { raw=nil }
                generationSeconds=Self.seconds(since:started)
                observer?.observe(.modelCall(stage:.generate, seconds:generationSeconds))
                stages.keep(raw, seconds:generationSeconds, for:generationKey)
            } else { continue }
            if stage == .generate { continue }
            if let end=request.workBudget.deadlineUnixMilliseconds, UnixMilliseconds.from(Date())>=end { throw FactExtractionError.timedOut("selected Tiny deadline") }
            guard let raw else {
                rejected.append("\(selection.key):incomplete_output")
                // The judge prefetch stage walks here too; only the extraction reports.
                if stage == nil { observer?.observe(.generation(sourceID:request.request.sourceID, span:index, selection:selection, prompt:prompt, raw:nil,
                                              seconds:generationSeconds, accepted:[], refusals:["\(selection.key):incomplete_output"])) }
                continue
            }
            let parsed=try parse(raw,selection:selection,text:span.text,date:date,speaker:speaker,rowID:request.request.sourceID+"#"+String(index))
            if stage == nil, let observer {
                observer.observe(.generation(sourceID:request.request.sourceID, span:index, selection:selection, prompt:prompt, raw:raw,
                    seconds:generationSeconds, accepted:parsed.accepted.map { FactParsedRow(fields:$0.canonicalValue.templatePayload!.fields,
                                                                                            evidence:$0.candidate.evidenceQuote) },
                    refusals:parsed.rejected))
            }
            for item in parsed.accepted {
                let payload=item.canonicalValue.templatePayload!
                // Identity excludes span provenance, but includes every extracted field and selected variant.
                let identity=payload.template+"."+(payload.variant ?? "")+"\u{0}"+payload.fields.keys.sorted().map { $0+"="+FactTemplateProjection.normalized(payload.fields[$0]!) }.joined(separator:"\u{0}")
                guard !seen.contains(identity) else { continue }
                // Only a candidate that will be stored is scored, so a repeat from a later
                // span is never sent to the judge.
                var confidence=item.candidate.confidence
                var judgeSource=FactJudgeSource.local
                if let judge {
                    let scoreKey=SelectedStageMemo.scoreKey(payload:payload,spanText:span.text,source:request.sourceAccess)
                    let judgeSeconds:Double
                    let judgment:FactJudgment
                    if let scoreKey, let kept=stages.score(scoreKey) { judgment=kept.value; judgeSeconds=kept.seconds }
                    else {
                        let started=ContinuousClock.now
                        judgment=try await Self.judgment(judge:judge,payload:payload,spanText:span.text,source:request.sourceAccess)
                        judgeSeconds=Self.seconds(since:started)
                        observer?.observe(.modelCall(stage:.judge, seconds:judgeSeconds))
                        if let scoreKey { stages.keep(judgment, seconds:judgeSeconds, for:scoreKey) }
                    }
                    var keep=true
                    switch judgment {
                    case .local(let value): confidence=value
                    case .jev(let pTrue, let cut):
                        // Jev decides against its template group's cut (`JevJudgeCuts`): at or above
                        // it the candidate is stored with p(true) as its confidence and the floor does
                        // not apply; below it the candidate is not stored.
                        confidence=pTrue; judgeSource = .jev; keep = pTrue >= cut
                    case .unjudged: break
                    }
                    if stage == nil {
                        observer?.observe(.judged(sourceID:request.request.sourceID, span:index, selection:selection,
                                                  fields:payload.fields, confidence:confidence, seconds:judgeSeconds))
                    }
                    guard keep else { rejected.append(payload.template+":"+Self.belowJevCutReason); continue }
                }
                seen.insert(identity)
                accepted.append(Self.scored(item,confidence:confidence,finderConfidence:finding.confidence,judgeSource:judgeSource))
            }
            rejected += parsed.rejected
        }
        if stage != nil { return nil }
        guard accepted.count<=request.workBudget.maximumFacts,accepted.count<=request.request.maximumFacts else { throw FactExtractionError.needsSubdivision("selected Tiny source fact budget exceeded") }
        let ids=request.shapeIDs.isEmpty ? FactShapeCatalog.shapes.map(\.id) : request.shapeIDs
        let response=FactExtractionResponse(sourceDigest:request.request.sourceDigest,providerID:spec.providerID,modelID:spec.modelID,modelVersion:spec.modelVersion,schemaVersion:spec.schemaVersion,candidates:accepted.map(\.candidate))
        return .init(response:response,canonicalCandidates:accepted,coverage:.init(requestedShapeIDs:ids,coveredSpansByShape:Dictionary(uniqueKeysWithValues:ids.map {($0,request.request.eligibleSourceSpans)}),complete:true),rejectedReasons:rejected,outcome:accepted.isEmpty ? (rejected.isEmpty ? .completeEmpty : .rejected) : .completeWithResults, stopReason:nil)
    }
    private static func seconds(since started:ContinuousClock.Instant) -> Double {
        let elapsed=ContinuousClock.now-started
        return Double(elapsed.components.seconds)+Double(elapsed.components.attoseconds)*1e-18
    }
}
