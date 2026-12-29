import FactExtractionKitProviders
import Foundation

/// A minimal cross-encoder v2 package shared by judge tests.
public enum CrossEncoderJudgeV2Package {
    /// The template digest pinned by the fixture manifest.
    public static let digest = "c4236ef2b29fcc514254f2f9c27210b20ab6f59720475dd5e1b7cc84f5d9c4bf"
    /// A valid cross-encoder v2 fixture manifest.
    public static var manifest: [String: Any] {
        let modelHash = FactJudgeStageVector.sha(Data("dummy".utf8))
        let fingerprint = FactJudgeStageVector.sha(Data("main.mlirb\0\(modelHash)\n".utf8))
        return ["schema_version": 2, "architecture": "cross-encoder-judge-v2", "runtime": "coreai",
                "prompt_format": "cross-encoder-nli-chunkmax-v2", "template_sha256": digest,
                "files": ["model": "model.aimodel", "tokenizer": "tokenizer.json"], "max_tokens": 512,
                "scores_columns": 3, "labels": 3, "support_index": 2, "rungs": [64, 128, 256, 512],
                "asset_sha256": fingerprint,
                "files_sha256": ["model.aimodel/main.mlirb": modelHash, "tokenizer.json": FactJudgeStageVector.sha(Data(tokenizer.utf8))]]
    }
    /// A fp16 package's manifest (32 score columns, support at 0, started on the neural engine), with each of
    /// `extraFiles` (path → text) pinned in `files_sha256`.
    public static func fp16Manifest(pinning extraFiles: [String: String]) throws -> [String: Any] {
        var fp16 = manifest
        fp16["scores_columns"] = 32; fp16["support_index"] = 0; fp16["start_chip"] = "neural_engine"
        guard var pins = fp16["files_sha256"] as? [String: String] else {
            throw CocoaError(.coderInvalidValue)
        }
        for (path, text) in extraFiles { pins[path] = FactJudgeStageVector.sha(Data(text.utf8)) }
        fp16["files_sha256"] = pins
        return fp16
    }
    /// Writes the package folder `manifest` describes, its model, tokenizer and `extraFiles` (path → text)
    /// beside it, and returns the folder; the caller deletes it.
    public static func writePackage(_ manifest: [String: Any], rawToken: String? = nil, extraFiles: [String: String] = [:]) throws -> URL {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root.appendingPathComponent("model.aimodel"), withIntermediateDirectories: true)
        try Data("dummy".utf8).write(to: root.appendingPathComponent("model.aimodel/main.mlirb"))
        try Data(tokenizer.utf8).write(to: root.appendingPathComponent("tokenizer.json"))
        for (path, text) in extraFiles { try Data(text.utf8).write(to: root.appendingPathComponent(path)) }
        var json = String(decoding: try JSONSerialization.data(withJSONObject: manifest), as: UTF8.self)
        if let rawToken { json = json.replacingOccurrences(of: "\"FLOAT_TOKEN\"", with: rawToken) }
        try Data(json.utf8).write(to: root.appendingPathComponent(FactJudgePackage.manifestName))
        return root
    }
    /// A minimal tokenizer for the fixture package.
    public static let tokenizer = #"""
    {"version":"1.0","truncation":null,"padding":null,
     "added_tokens":[
       {"id":0,"content":"[PAD]","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true},
       {"id":1,"content":"[CLS]","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true},
       {"id":2,"content":"[SEP]","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true},
       {"id":3,"content":"[UNK]","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true}],
     "normalizer":{"type":"Sequence","normalizers":[{"type":"Replace","pattern":{"Regex":"\\s{2,}|[\\n\\r\\t]"},"content":" "},{"type":"NFC"},{"type":"Strip","strip_left":false,"strip_right":true}]},
     "pre_tokenizer":{"type":"Metaspace","replacement":"▁","prepend_scheme":"always","split":true},
     "post_processor":{"type":"TemplateProcessing",
       "single":[{"SpecialToken":{"id":"[CLS]","type_id":0}},{"Sequence":{"id":"A","type_id":0}},{"SpecialToken":{"id":"[SEP]","type_id":0}}],
       "pair":[{"SpecialToken":{"id":"[CLS]","type_id":0}},{"Sequence":{"id":"A","type_id":0}},{"SpecialToken":{"id":"[SEP]","type_id":0}},{"Sequence":{"id":"B","type_id":1}},{"SpecialToken":{"id":"[SEP]","type_id":0}}],
       "special_tokens":{"[CLS]":{"id":"[CLS]","ids":[1],"tokens":["[CLS]"]},"[SEP]":{"id":"[SEP]","ids":[2],"tokens":["[SEP]"]}}},
     "decoder":{"type":"Metaspace","replacement":"▁","prepend_scheme":"always","split":true},
     "model":{"type":"Unigram","unk_id":3,"byte_fallback":false,"vocab":[["[PAD]",0.0],["[CLS]",0.0],["[SEP]",0.0],["[UNK]",0.0],["▁a",-1.0]]}}
    """#

}
