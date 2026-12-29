import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - fact_extractor_models (Distilled Fact Extraction v20)

    static let factExtractorModelsTable = TableDeclaration(
        name: "fact_extractor_models",
        columns: [
            .text("recipe_id"),
            .text("provider_id"),
            .text("model_id"),
            .text("model_version"),
            .text("schema_version"),
            .text("extractor_kind"),
            .int("maximum_input_characters"),
            .int("maximum_facts_per_source"),
            ColumnDeclaration(name: "is_active", type: .int, nullable: false,
                              defaultValue: .int(0)),
            .json("ext", nullable: true),
        ],
        primaryKey: ["recipe_id"]
    )

    package static let factExtractorModelsDDL = """
        CREATE TABLE IF NOT EXISTS "fact_extractor_models" (
            "recipe_id"                 TEXT NOT NULL,
            "provider_id"               TEXT NOT NULL,
            "model_id"                  TEXT NOT NULL,
            "model_version"             TEXT NOT NULL,
            "schema_version"            TEXT NOT NULL,
            "extractor_kind"            TEXT NOT NULL,
            "maximum_input_characters"  INTEGER NOT NULL,
            "maximum_facts_per_source"  INTEGER NOT NULL,
            "is_active"                 INTEGER NOT NULL DEFAULT 0,
            "ext"                       BLOB,
            PRIMARY KEY ("recipe_id")
        )
        """
}
