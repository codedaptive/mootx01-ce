/// The classifier worker's golden frames.
/// The golden frames are the Rust port's too (`model_runtime_kit::classifier_worker`
/// `golden_frames_decode_in_both_ports`): the contract is one contract.
enum ClassifierWireGolden {
    static let descriptor = #"{"packageID":"p","checkpointRevision":"r","assets":[{"name":"member_manifest.json","path":"/m/member_manifest.json","sha256":"0000000000000000000000000000000000000000000000000000000000000000","bytes":2}],"tokenizerHash":"","architecture":"arctic-finder-member-coreai","precision":"fp16","backendABI":"arctic-finder-member-v1","adapterVersion":"kgf-finders-selected-tiny-v2","supportedTaskKinds":["classification"],"languages":["en"],"inputLimit":65536,"outputLimit":0,"installedBytes":2,"estimatedPeakBytes":100}"#
    static let load = #"{"protocolVersion":6,"requestId":7,"classifierLoad":{"descriptor":"# + descriptor + #","judgeTemplateSha256":"abc"}}"#
    /// A judge-less load: `judgeTemplateSha256` is omitted, never null.
    static let loadWithoutJudge = #"{"protocolVersion":6,"requestId":7,"classifierLoad":{"descriptor":"# + descriptor + #"}}"#
    /// A shaped prompt carries its whole work budget (Rust carries a shaped prompt as an opaque `MootAIPayload`: no Rust twin).
    static let shaped = #"{"protocolVersion":6,"requestId":3,"shapedPrompt":{"prompt":"p","maximumInputTokens":6144,"maximumChunks":2,"maximumFacts":4,"deadlineUnixMilliseconds":1790000000000}}"#
    static let classify = #"{"protocolVersion":6,"requestId":8,"classify":{"packageId":"p","text":"Ada wrote","labels":[{"id":"born","text":"born in"}],"multiLabel":true,"taskRecipe":"kgf-finders-v2","limit":1,"deadlineUnixMilliseconds":1790000000000}}"#
    static let unload = #"{"protocolVersion":6,"requestId":9,"classifierUnload":{"packageId":"p"}}"#
    static let classification = #"{"protocolVersion":6,"requestId":8,"classification":{"scores":[{"labelId":"born","value":0.8125}],"coveredLabels":1,"truncated":false}}"#
    static let acknowledgement = #"{"protocolVersion":6,"requestId":9,"acknowledgedPackageId":"p"}"#
    static let failure = #"{"protocolVersion":6,"requestId":8,"error":"reservedMarker","runtimeFailure":"reservedMarker"}"#
    /// LLMLingua's token-score generation: the rendered input and the output cross as text.
    static let generate = #"{"protocolVersion":6,"requestId":10,"generate":{"packageId":"p","renderedInput":"{\"ids\":[101,7]}","maximumOutputTokens":512,"deadlineUnixMilliseconds":1790000000000}}"#
    static let generation = #"{"protocolVersion":6,"requestId":10,"generation":{"text":"{\"scores\":[0.5]}","stopReason":"token-scores","inputTokens":2,"outputTokens":2}}"#
    /// A generation without token counts omits them, never null.
    static let generationWithoutCounts = #"{"protocolVersion":6,"requestId":10,"generation":{"text":"x","stopReason":"s"}}"#
}
