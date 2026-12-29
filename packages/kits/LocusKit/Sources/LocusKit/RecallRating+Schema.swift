import Foundation
import PersistenceKit

public extension RecallRating {
    static let tableName = "recall_ratings"

    static let schema = SchemaDeclaration(
        kitID: "GLKRecallRatings",
        version: 1,
        tables: [
            TableDeclaration(
                name: tableName,
                columns: [
                    .text("drawer_id", nullable: false),
                    .float("rating", nullable: false),
                    .int("contests", nullable: false),
                    .timestamp("updated_at", nullable: false),
                ],
                primaryKey: ["drawer_id"]
            )
        ]
    )
}
