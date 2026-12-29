import PersistenceKit

extension SQLiteStorage {
    public func schemaLadderBase() -> SchemaLadderBase? { SchemaLadderBase(self) }
}
