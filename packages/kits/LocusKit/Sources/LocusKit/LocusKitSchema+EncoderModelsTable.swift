import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - encoder_models (Encoder Rerank Program §2)

    /// The span-encoder registry: one row per encoder per device,
    /// one row active at a time, marked by bit 0 of `is_active`. The active row is what
    /// the recall stage and the span-encode duty read; `EncoderModelStore` is
    /// the only writer (`upsert`, `activate`).
    ///
    /// Column notes. `model_id` is `<model>-w<window_words>`: the span
    /// window is part of the identity, so a different window is a different
    /// index and is never compared. `model_version` is the weights revision;
    /// a weights change is a new version and a re-index. `query_prefix` /
    /// `doc_prefix` are "" when the model card has none. `pooling` is "mean"
    /// or "cls". `tokenizer_hash` is the sha256 hex of the vendored vocab
    /// file, checked at load. `overlap_divisor` 2 = half overlap (step =
    /// window / 2). `max_spans` caps the spans per drawer (32). `max_sequence`
    /// is the model's token limit. `is_active` is INTEGER per house style
    /// (no Bool stored properties). `ext` is the fleet forward-compat slot.
    static let encoderModelsTable = TableDeclaration(
        name: "encoder_models",
        columns: [
            .text("model_id"),
            .text("model_version"),
            .int("dim"),
            .text("query_prefix"),
            .text("doc_prefix"),
            .text("pooling"),
            .text("tokenizer_hash"),
            .int("window_words"),
            .int("overlap_divisor"),
            .int("max_spans"),
            .int("max_sequence"),
            // is_active: 1 = the configured model on this device, 0 = registered
            // but idle. INTEGER per house style; decoded by a computed Bool.
            ColumnDeclaration(name: "is_active", type: .int, nullable: false,
                              defaultValue: .int(0)),
            .json("ext", nullable: true),
        ],
        primaryKey: ["model_id"]
    )

    package static let encoderModelsDDL = """
        CREATE TABLE IF NOT EXISTS "encoder_models" (
            "model_id"        TEXT NOT NULL,
            "model_version"   TEXT NOT NULL,
            "dim"             INTEGER NOT NULL,
            "query_prefix"    TEXT NOT NULL,
            "doc_prefix"      TEXT NOT NULL,
            "pooling"         TEXT NOT NULL,
            "tokenizer_hash"  TEXT NOT NULL,
            "window_words"    INTEGER NOT NULL,
            "overlap_divisor" INTEGER NOT NULL,
            "max_spans"       INTEGER NOT NULL,
            "max_sequence"    INTEGER NOT NULL,
            "is_active"       INTEGER NOT NULL DEFAULT 0,
            "ext"             TEXT NULL,
            PRIMARY KEY ("model_id")
        )
        """
}
