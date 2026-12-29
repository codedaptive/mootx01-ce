import PersistenceKit

package let openExistingLegacyTable = TableDeclaration(
    name: "legacy", columns: [.text("id"), .text("body")], primaryKey: ["id"])

package let openExistingCreateLegacy = "CREATE TABLE legacy (id TEXT PRIMARY KEY, body TEXT)"
package let openExistingSeedLegacy = "INSERT INTO legacy (id, body) VALUES ('row-1', 'hello legacy')"

package func openExistingLegacySchema(version: Int, tables: [TableDeclaration] = [openExistingLegacyTable]) -> SchemaDeclaration {
    SchemaDeclaration(kitID: "legacy", version: version, tables: tables)
}
